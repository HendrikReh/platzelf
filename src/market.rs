//! Who joins, who leaves and what it takes. Rival clubs follow the same talent rules.
use crate::{
    chronicle::Mark,
    club::{local_wage, market_value, round_sum},
    grounds::{Facility, Grounds},
    life::Trait,
    model::{Game, Player, Rng, Role, Team},
    stories::Post,
    week::News,
    world::{NEEDS, newcomer, squad_size},
};
use serde::{Deserialize, Serialize};

/// Transfer windows by league day: before the season and around the turn of the year.
pub const SUMMER: std::ops::RangeInclusive<usize> = 0..=2;
pub const WINTER: std::ops::RangeInclusive<usize> = 15..=18;
pub const SMALLEST: usize = 15;
pub const LARGEST: usize = 28;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Reason {
    Minutes,
    Friends,
    Distance,
    Money,
    Ambition,
}
impl Reason {
    pub fn text(self) -> &'static str {
        tr!([
            "reason.minutes",
            "reason.friends",
            "reason.distance",
            "reason.money",
            "reason.ambition",
        ][self as usize])
    }
}
/// What a club offers, or what a player and his club want.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Terms {
    pub fee: i32,
    pub wage: i32,
    pub years: usize,
    /// 0 squad, 1 regular minutes, 2 first choice.
    pub role: u8,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Candidate {
    pub player: Player,
    pub from: Option<usize>,
    pub reason: Reason,
    pub wants: Terms,
    /// A visible counter-offer after the first talk.
    pub counter: Option<Terms>,
    pub closed: bool,
    /// Another club that would like to sign the player.
    pub bidder: Option<usize>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Yes,
    Counter,
    No,
    Impossible,
    /// Another club was faster.
    Lost,
}
impl Candidate {
    pub fn new(player: Player, from: Option<usize>, club: &Team, r: &mut Rng) -> Self {
        let reason = match r.pick(10) {
            0..=2 => Reason::Minutes,
            3 | 4 => Reason::Friends,
            5 | 6 => Reason::Distance,
            7 | 8 => Reason::Money,
            _ => Reason::Ambition,
        };
        let rating = player.overall();
        let better = club
            .players
            .iter()
            .filter(|p| p.role == player.role && p.overall() > rating)
            .count();
        let factor = match reason {
            Reason::Money => 1.35,
            Reason::Friends | Reason::Distance => 0.85,
            _ => 1.,
        } * (0.95 + 0.2 * r.unit());
        let role = match (reason, better) {
            (Reason::Minutes, 0..=1) | (_, 0) => 2,
            (Reason::Minutes, _) | (_, 1 | 2) => 1,
            _ => 0,
        };
        let fee = if from.is_some() {
            round_sum(
                market_value(rating, player.potential, player.age) as f32 * (0.9 + 0.35 * r.unit()),
            )
        } else {
            0
        };
        let wants = Terms {
            fee,
            wage: round_sum(local_wage(rating, club.tier) as f32 * factor).max(2),
            years: if player.age < 30 { 2 } else { 1 },
            role,
        };
        Self {
            player,
            from,
            reason,
            wants,
            counter: None,
            closed: false,
            bidder: None,
        }
    }
    /// One offer, one counter, one decision.
    pub fn answer(&mut self, offer: Terms) -> Answer {
        let w = self.wants;
        let fee = if w.fee == 0 {
            1.
        } else {
            offer.fee as f32 / w.fee as f32
        };
        let pay = offer.wage as f32 / w.wage as f32
            + (f32::from(offer.role) - f32::from(w.role))
                * if self.reason == Reason::Minutes {
                    0.25
                } else {
                    0.12
                }
            + (offer.years as f32 - w.years as f32).clamp(-1., 1.) * 0.03;
        if fee >= 0.93 && pay >= 0.95 {
            return Answer::Yes;
        }
        if self.counter.is_some() || fee < 0.6 || pay < 0.6 {
            self.closed = true;
            return Answer::No;
        }
        self.counter = Some(Terms {
            fee: if fee >= 0.93 { offer.fee } else { w.fee },
            wage: offer.wage.max(w.wage),
            years: w.years.max(offer.years),
            role: offer.role.max(w.role),
        });
        Answer::Counter
    }
}
fn starters(role: Role) -> usize {
    match role {
        Role::CentreBack | Role::CentreMid | Role::Striker => 2,
        _ => 1,
    }
}
/// Value for the future: strength now plus what is still likely to come.
fn worth(p: &Player) -> f32 {
    p.overall()
        + (p.potential - p.overall()).max(0.) * ((26. - f32::from(p.age)) / 9.).clamp(0., 0.8)
        - (f32::from(p.age) - 31.).max(0.) * 1.2
}
/// The least useful player whose position stays covered.
fn surplus(t: &Team) -> usize {
    (0..t.players.len())
        .filter(|&i| {
            let role = t.players[i].role;
            let need = NEEDS.iter().find(|n| n.0 == role).map_or(0, |n| n.1);
            t.players.iter().filter(|p| p.role == role).count() > need
        })
        .min_by(|&a, &b| worth(&t.players[a]).total_cmp(&worth(&t.players[b])))
        .unwrap_or(t.players.len() - 1)
}
impl Team {
    pub fn index(&self, id: u32) -> Option<usize> {
        self.players.iter().position(|p| p.id == id)
    }
    /// Mean rating of the whole squad.
    pub fn strength(&self) -> f32 {
        self.players.iter().map(|p| p.overall()).sum::<f32>() / self.players.len().max(1) as f32
    }
    fn covers(&self, role: Role) -> usize {
        self.players.iter().filter(|p| p.role == role).count()
    }
    /// Close gaps with free players first and unknown newcomers second.
    fn fill(&mut self, free: &mut Vec<Player>, r: &mut Rng, serial: &mut u32) {
        // A squad above its means is completed with cheaper players.
        let excess = (self.strength() - self.level).clamp(-1.5, 5.);
        for (role, count) in NEEDS {
            while self.covers(role) < count {
                let known = (0..free.len())
                    .filter(|&i| {
                        free[i].role == role && (free[i].overall() - self.level + 1.5).abs() < 4.5
                    })
                    .max_by(|&a, &b| free[a].overall().total_cmp(&free[b].overall()));
                let p = known.map(|i| free.swap_remove(i)).unwrap_or_else(|| {
                    let age = 18 + r.pick(13) as u8;
                    let level = self.level - 1. - excess + r.normal() * 2.8;
                    newcomer(r, self.nation, role, age, level, serial)
                });
                self.players.push(p);
            }
        }
        while self.players.len() < squad_size(self.tier) {
            let role = NEEDS[1 + r.pick(NEEDS.len() - 1)].0;
            let age = 18 + r.pick(9) as u8;
            let level = self.level - 2. - excess + r.normal() * 2.8;
            self.players
                .push(newcomer(r, self.nation, role, age, level, serial));
        }
    }
}
impl Game {
    pub fn window(&self) -> bool {
        !self.midweek
            && (SUMMER.contains(&self.day) || WINTER.contains(&self.day) || self.in_break())
            && self.live.time == 0
    }
    /// The winter break of smaller divisions falls between two of their rounds.
    fn in_break(&self) -> bool {
        let half = self.divisions[self.league()].len() - 1;
        half < 15 && self.day == crate::world::DAYS - half
    }
    /// Between two seasons: retirements, youngsters and the big market.
    pub(crate) fn summer(&mut self) {
        self.books_closed = self.books;
        self.books = Default::default();
        self.emigrate(true);
        for id in 0..self.teams.len() {
            let own = id == self.manager;
            let mut i = 0;
            while i < self.teams[id].players.len() {
                let p = &self.teams[id].players[i];
                if self.rng.unit() < p.retiring() {
                    let p = self.teams[id].players.remove(i);
                    self.farewell(p, id, own);
                } else {
                    i += 1;
                }
            }
            self.academy(id, own);
        }
        self.contracts_end();
        self.trade(true);
        self.emigrate(false);
        self.scout();
    }
    /// Nobody waits for a club for ever. Good players soon find one overseas.
    fn emigrate(&mut self, all: bool) {
        for p in std::mem::take(&mut self.free) {
            let go = ((p.overall() - 62.) / 26.).clamp(0.2, 0.95);
            if !all && p.age < 34 && self.rng.unit() > go {
                self.free.push(p);
            } else {
                let end = self.year + usize::from(34_u8.saturating_sub(p.age));
                for a in self.alumni.iter_mut().filter(|a| a.id == p.id) {
                    a.overseas = Some(end);
                }
            }
        }
    }
    fn farewell(&mut self, p: Player, club: usize, own: bool) {
        let (games, goals) = p.at_club(club, own);
        for old in self.alumni.iter_mut().filter(|a| a.id == p.id) {
            old.retired = Some(self.year);
        }
        if own {
            self.tell(News::Retired {
                name: p.full_name(),
                age: p.age,
                games,
                goals,
            });
        }
        if own {
            self.remember_player(&p, true);
        }
    }
    /// Regulars stay in the club's memory after they leave.
    fn remember_player(&mut self, p: &Player, retired: bool) {
        let club = self.manager;
        let (games, goals) = p.at_club(club, true);
        if games < 40 {
            return;
        }
        self.alumni.retain(|a| a.id != p.id || a.club != club);
        self.alumni.push(crate::life::Alumnus {
            id: p.id,
            name: p.full_name(),
            role: p.role,
            face: p.face,
            nation: p.nation,
            traits: p.traits.clone(),
            games,
            goals,
            club,
            since: p
                .seasons
                .iter()
                .find(|s| s.club == club)
                .map_or(self.year, |s| s.year),
            until: self.year,
            retired: retired.then_some(self.year),
            homegrown: p.homegrown,
            coach: None,
            overseas: None,
        });
    }
    /// A talent from the youth teams moves up. Returns the name.
    pub(crate) fn discover(&mut self, id: usize, extra: f32) -> String {
        let own = id == self.manager;
        let t = &self.teams[id];
        let role = NEEDS[self.rng.pick(NEEDS.len())].0;
        let age = 16 + self.rng.pick(3) as u8;
        let mut talent = t.level + 0.8 + extra + self.rng.normal() * 4.5;
        if own {
            talent += t.grounds.talent(t.tier);
            if t.has(Post::Youth) {
                talent += 1.2;
            }
        }
        if role == Role::Keeper {
            talent -= 2.; // Keepers stay at their best for longer.
        }
        let raw = talent - (24. - f32::from(age)) * 1.9 + self.rng.normal() * 1.5;
        let (nation, level) = (t.nation, raw.max(t.level - 17.));
        let mut p = Player::create(&mut self.rng, nation, role, age, level, talent.max(level));
        self.serial += 1;
        p.id = self.serial;
        p.known = 0.15;
        p.homegrown = true;
        if own {
            p.wage = (local_wage(p.overall(), self.teams[id].tier) / 2).max(1);
            p.until = self.year + 3;
        }
        let name = p.full_name();
        self.teams[id].players.push(p);
        name
    }
    fn academy(&mut self, id: usize, own: bool) {
        let level = self.teams[id].grounds.level(Facility::Academy);
        let count = if own {
            Grounds::youngsters(level)
        } else {
            1 + self.rng.pick(2)
        };
        // Once in a while a village produces an exceptional year.
        let golden = self.rng.unit() < 0.025;
        let mut names = vec![];
        for _ in 0..count {
            let name = self.discover(id, if golden { 7. } else { 0. });
            names.push(name);
        }
        if own {
            self.tell(News::Youth {
                names: names.join(", "),
                golden,
            });
        }
    }
    /// Pay a player of the managed club asks for in a new contract.
    pub fn demand(&self, p: &Player) -> Terms {
        let rating = p.overall() + (p.potential - p.overall()).max(0.) * 0.2;
        let usual = local_wage(rating, self.club().tier);
        let factor = if p.is(Trait::Loyal) {
            0.88
        } else if p.is(Trait::Ambitious) {
            1.15
        } else {
            1.
        } * (1.12 - p.morale / 600.)
            * self.spoilt();
        Terms {
            fee: 0,
            wage: round_sum(usual as f32 * factor).max(p.wage * 4 / 5).max(1),
            years: if p.age < 24 {
                3
            } else if p.age < 31 {
                2
            } else {
                1
            },
            role: p.promise,
        }
    }
    /// Strength of the players who would think about joining. Nobody moves up a division
    /// with last year's squad only, and success makes a club attractive.
    pub fn appeal(&self) -> f32 {
        let t = self.club();
        t.level.max(crate::world::tier_level(t.tier) - 1.) + 3. * self.glory / 100.
    }
    /// After great seasons everybody asks for more, up to a quarter.
    pub fn spoilt(&self) -> f32 {
        1. + 0.25 * self.glory / 100.
    }
    pub(crate) fn extend(&mut self, id: u32, terms: Terms) {
        let year = self.year;
        if let Some(p) = self.player_mut(id) {
            p.wage = terms.wage;
            p.until = p.until.max(year) + terms.years;
            p.leaving = false;
            p.cheer(6.);
        }
    }
    /// Contracts nobody has settled: the assistant keeps the best the club can afford.
    fn contracts_end(&mut self) {
        let year = self.year;
        let id = self.manager;
        let budget = self.board.wages();
        let tier = self.club().tier;
        let mut open: Vec<(f32, u32)> = self
            .club()
            .players
            .iter()
            .filter(|p| p.until <= year)
            .map(|p| {
                (
                    worth(p) - local_wage(p.overall(), tier) as f32 / budget.max(1) as f32 * 20.,
                    p.id,
                )
            })
            .collect();
        open.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut spent: i32 = self
            .club()
            .players
            .iter()
            .filter(|p| p.until > year)
            .map(|p| p.wage)
            .sum();
        for (_, number) in open {
            let p = self.player(number).expect("still in the squad").clone();
            let terms = self.demand(&p);
            // Amateurs without playing time look for another hobby or another team.
            let bored = !self.club().pro && p.age > 20 && p.share < 0.15 && self.rng.unit() < 0.35;
            let dear = spent + terms.wage > budget
                && terms.wage > local_wage(self.club().level - 4., tier)
                || terms.wage > budget / 4;
            // The bench is long enough without him.
            let spare = self.club().players.len() > squad_size(self.club().tier) + 2
                && p.share < 0.25
                && p.age > 21;
            if p.leaving || bored || dear || spare {
                let i = self.teams[id].index(number).expect("still in the squad");
                let mut p = self.teams[id].players.remove(i);
                self.remember_player(&p, false);
                self.tell(News::Expired {
                    name: p.full_name(),
                });
                p.wage = 0;
                p.leaving = false;
                self.free.push(p);
            } else {
                spent += terms.wage;
                self.extend(number, terms);
            }
        }
        while self.club().players.len() > LARGEST {
            let i = surplus(self.club());
            let mut p = self.teams[id].players.remove(i);
            self.tell(News::Expired {
                name: p.full_name(),
            });
            p.wage = 0;
            self.free.push(p);
        }
    }
    /// Shortly before a window closes the assistant fills the gaps the manager left.
    pub(crate) fn complete_squad(&mut self) {
        let size = squad_size(self.club().tier) - 2;
        while self.club().players.len() < size {
            let t = self.club();
            let spare = self.board.wages() - t.weekly_wages();
            let best = (0..self.candidates.len())
                .filter(|&i| {
                    let c = &self.candidates[i];
                    c.wants.fee == 0
                        && !c.closed
                        && c.wants.wage <= spare.max(local_wage(t.level - 2., t.tier))
                })
                .max_by_key(|&i| {
                    let p = &self.candidates[i].player;
                    let need = NEEDS.iter().find(|n| n.0 == p.role).map_or(0, |n| n.1);
                    let gap = need as i32 - t.covers(p.role) as i32;
                    gap * 600 + (worth(p) * 100.) as i32
                });
            let Some(i) = best else { break };
            let terms = self.candidates[i].wants;
            self.complete(i, terms);
        }
        self.keep_playable();
        self.note_eleven();
        self.refresh_live();
    }
    /// Stronger clubs pick from weaker ones, everybody replaces what is missing.
    pub(crate) fn trade(&mut self, summer: bool) {
        type Entry = (f32, usize, u32, u8);
        let mut market: Vec<(Role, Vec<Entry>)> = NEEDS.iter().map(|n| (n.0, vec![])).collect();
        for (club, t) in self.teams.iter().enumerate() {
            if club == self.manager {
                continue;
            }
            for p in &t.players {
                if let Some((_, list)) = market.iter_mut().find(|(r, _)| *r == p.role) {
                    list.push((p.overall(), club, p.id, p.age));
                }
            }
        }
        for (_, list) in &mut market {
            list.sort_by(|a, b| b.0.total_cmp(&a.0));
        }
        let mut order: Vec<usize> = (0..self.teams.len())
            .filter(|&i| i != self.manager)
            .collect();
        order.sort_by(|&a, &b| self.teams[b].level.total_cmp(&self.teams[a].level));
        let mut lost = vec![0; self.teams.len()];
        let mut moved = std::collections::HashSet::new();
        for &club in &order {
            let mut buys = if summer { 2 } else { self.rng.pick(4) / 3 };
            let turn = self.rng.pick(market.len());
            for k in 0..market.len() {
                if buys == 0 {
                    break;
                }
                let (role, list) = &market[(turn + k) % market.len()];
                let t = &self.teams[club];
                let mut own: Vec<f32> = t
                    .players
                    .iter()
                    .filter(|p| p.role == *role)
                    .map(|p| p.overall())
                    .collect();
                own.sort_by(|a, b| b.total_cmp(a));
                let weakest = own.get(starters(*role) - 1).copied().unwrap_or(0.);
                if weakest > t.level + 1. {
                    continue;
                }
                let from = list.partition_point(|e| e.0 > t.level + 4.5);
                let to = list.partition_point(|e| e.0 > (weakest + 1.5).max(t.level - 1.));
                let abroad = self.rng.unit() < if t.tier == 5 { 0.3 } else { 0.05 };
                let fits: Vec<&Entry> = list[from..to]
                    .iter()
                    .filter(|e| {
                        let seller = &self.teams[e.1];
                        seller.level < t.level - 1.
                            && e.3 <= 30
                            && lost[e.1] < 2
                            && !moved.contains(&e.2)
                            && (abroad || seller.nation == t.nation)
                    })
                    .take(12)
                    .collect();
                if fits.is_empty() {
                    continue;
                }
                let &&(rating, seller, id, _) = &fits[self.rng.pick(fits.len())];
                let i = self.teams[seller].index(id).expect("listed players exist");
                let p = self.teams[seller].players.remove(i);
                if rating > 80.
                    || self.teams[club].tier == self.club().tier && rating > self.club().level + 2.
                {
                    self.gossip.push((p.full_name(), seller, club));
                }
                moved.insert(id);
                lost[seller] += 1;
                buys -= 1;
                self.teams[club].players.push(p);
            }
        }
        for &club in &order {
            let t = &mut self.teams[club];
            let size = squad_size(t.tier);
            while t.players.len() > size + 1
                || t.players.len() > size - 3 && {
                    let i = surplus(t);
                    worth(&t.players[i]) < t.level - 8.
                }
            {
                let i = surplus(t);
                let mut p = t.players.remove(i);
                p.wage = 0;
                self.free.push(p);
            }
            // Players who have outgrown the club look for something better.
            if summer && t.strength() > t.level + 1.2 {
                let mut stars: Vec<usize> = (0..t.players.len())
                    .filter(|&i| t.players[i].overall() > t.level + 4.)
                    .collect();
                stars.sort_by(|&a, &b| t.players[b].overall().total_cmp(&t.players[a].overall()));
                stars.truncate(2);
                stars.sort_by(|a, b| b.cmp(a));
                for i in stars {
                    self.free.push(t.players.remove(i));
                }
            }
            t.fill(&mut self.free, &mut self.rng, &mut self.serial);
        }
        self.keep_playable();
    }
    /// The assistant finds helpers before the managed squad becomes too small.
    pub fn keep_playable(&mut self) {
        let year = self.year;
        let t = &mut self.teams[self.manager];
        let mut added = vec![];
        for (role, need) in [
            (Role::Keeper, 1),
            (Role::CentreBack, 2),
            (Role::CentreMid, 2),
            (Role::Striker, 1),
        ] {
            while t.covers(role) < need || role == Role::Striker && t.players.len() < SMALLEST {
                let role = if t.covers(role) < need {
                    role
                } else {
                    NEEDS[1 + self.rng.pick(NEEDS.len() - 1)].0
                };
                let age = 20 + self.rng.pick(12) as u8;
                let level = t.level - 5. + self.rng.normal() * 2.;
                let mut p = newcomer(&mut self.rng, t.nation, role, age, level, &mut self.serial);
                p.wage = local_wage(p.overall(), t.tier);
                p.until = year + 1;
                added.push(p.full_name());
                t.players.push(p);
            }
        }
        if !added.is_empty() {
            self.tell(News::Helpers {
                names: added.join(", "),
            });
        }
    }
    /// Players the staff can recommend for this window.
    pub(crate) fn scout(&mut self) {
        self.candidates.clear();
        let more = Grounds::network(self.club().grounds.level(Facility::Scouting))
            + 2 * usize::from(self.club().has(Post::Scout));
        self.search(5 + more / 2, 6 + more.div_ceil(2), 2);
    }
    /// Somebody new turns up in every week of an open window.
    pub(crate) fn search_on(&mut self) {
        if self.candidates.len() < 14 {
            self.search(1, 1, 0);
        }
    }
    fn search(&mut self, from_free: usize, from_clubs: usize, talents: usize) {
        let level = self.appeal();
        let nation = self.club().nation;
        let mut found: Vec<(Player, Option<usize>)> = vec![];
        let mut seen: std::collections::HashSet<u32> =
            self.candidates.iter().map(|c| c.player.id).collect();
        // Every other name should be better than somebody in the first eleven.
        let weakest: Vec<(Role, f32)> = NEEDS
            .iter()
            .map(|&(role, _)| {
                let mut own: Vec<f32> = self
                    .club()
                    .players
                    .iter()
                    .filter(|p| p.role == role)
                    .map(|p| p.overall())
                    .collect();
                own.sort_by(|a, b| b.total_cmp(a));
                (role, own.get(starters(role) - 1).copied().unwrap_or(0.))
            })
            .collect();
        let helps = |p: &Player| {
            weakest
                .iter()
                .any(|&(role, rating)| role == p.role && p.overall() > rating + 0.7)
        };
        let scouts = self.club().grounds.level(Facility::Scouting);
        let reach = level - 6. ..level + 7. + 0.4 * f32::from(scouts);
        // Free players close to the level of the squad.
        let mut free: Vec<usize> = (0..self.free.len())
            .filter(|&i| {
                let p = &self.free[i];
                reach.contains(&p.overall())
                    && (p.nation == nation || self.club().pro || p.nation == 0)
            })
            .collect();
        self.rng.shuffle(&mut free);
        // Helpful players first, for the first half of the places.
        let half = free.len().min(from_free.div_ceil(2));
        for k in 0..half {
            if let Some(n) = (k..free.len()).find(|&n| helps(&self.free[free[n]])) {
                free.swap(k, n);
            }
        }
        for &i in free.iter().take(from_free) {
            if seen.insert(self.free[i].id) {
                found.push((self.free[i].clone(), None));
            }
        }
        // Reserves elsewhere who would rather play here.
        let mut bench = vec![];
        for (club, t) in self.teams.iter().enumerate() {
            if club == self.manager
                || t.nation != nation && !self.club().pro
                || (t.level - level).abs() > 9.
            {
                continue;
            }
            for p in &t.players {
                let better = t
                    .players
                    .iter()
                    .filter(|q| q.role == p.role && q.overall() > p.overall())
                    .count();
                if better >= starters(p.role) && reach.contains(&p.overall()) {
                    bench.push((club, p.id, helps(p)));
                }
            }
        }
        self.rng.shuffle(&mut bench);
        let half = bench.len().min(from_clubs.div_ceil(2));
        for k in 0..half {
            if let Some(n) = (k..bench.len()).find(|&n| bench[n].2) {
                bench.swap(k, n);
            }
        }
        for &(club, id, _) in bench.iter().take(from_clubs) {
            let i = self.teams[club].index(id).expect("just listed");
            if seen.insert(id) {
                found.push((self.teams[club].players[i].clone(), Some(club)));
            }
        }
        for _ in 0..talents {
            let role = NEEDS[self.rng.pick(NEEDS.len())].0;
            let age = 17 + self.rng.pick(3) as u8;
            let talent = level + 2.5 + self.rng.normal() * 4.;
            let raw = talent - (24. - f32::from(age)) * 1.8;
            let mut p = Player::create(
                &mut self.rng,
                nation,
                role,
                age,
                raw.max(level - 14.),
                talent,
            );
            self.serial += 1;
            p.id = self.serial;
            p.known = 0.12;
            found.push((p, None));
        }
        for (p, from) in found {
            let club = &self.teams[self.manager];
            let mut c = Candidate::new(p, from, club, &mut self.rng);
            // Who could play at a higher level wants to be paid for the step down.
            let step = (c.player.overall() - level - 3.).max(0.);
            let factor = (1. + (self.spoilt() - 1.) * 0.5) * (1. + 0.06 * step);
            c.wants.wage = (c.wants.wage as f32 * factor) as i32;
            let eye = if self.club().has(Post::Scout) {
                0.1
            } else {
                0.
            };
            c.player.known = (c.player.known + Grounds::insight(scouts) + eye).min(1.);
            c.bidder = self.competitor(&c.player, from);
            self.candidates.push(c);
        }
        self.candidates
            .sort_by(|a, b| b.player.overall().total_cmp(&a.player.overall()));
    }
    /// Make an offer to a candidate. A yes completes the move at once.
    pub fn offer(&mut self, index: usize, offer: Terms) -> Answer {
        let t = self.club();
        if !self.window()
            || t.players.len() >= LARGEST
            || offer.fee > t.money.min(self.board.purse()).max(0)
            || t.weekly_wages() + offer.wage > self.board.wages() * 6 / 5
            || self.ban_on_transfers
            || self.forbids(offer.fee)
        {
            return Answer::Impossible;
        }
        let answer = self.candidates[index].answer(offer);
        if answer == Answer::Yes {
            self.complete(index, offer);
        } else if let Some(club) = self.candidates[index].bidder
            && (answer == Answer::No || self.rng.unit() < 0.4)
        {
            self.outbid(index, club);
            return Answer::Lost;
        }
        answer
    }
    /// The player signs for somebody else.
    fn outbid(&mut self, index: usize, club: usize) {
        // The next opponent may be the one who gains or loses a player.
        self.note_eleven();
        let c = self.candidates.remove(index);
        let id = c.player.id;
        let player = if let Some(from) = c.from {
            self.teams[from].index(id).map(|i| {
                let p = self.teams[from].players.remove(i);
                let mut free = std::mem::take(&mut self.free);
                self.teams[from].fill(&mut free, &mut self.rng, &mut self.serial);
                self.free = free;
                p
            })
        } else {
            self.free
                .iter()
                .position(|p| p.id == id)
                .map(|i| self.free.remove(i))
                .or(Some(c.player))
        };
        if let Some(p) = player {
            self.tell(News::Outbid {
                name: p.full_name(),
                club,
            });
            self.teams[club].players.push(p);
        }
        self.refresh_live();
    }
    /// Bidders do not wait for ever.
    pub(crate) fn bidders(&mut self) {
        for i in (0..self.candidates.len()).rev() {
            if let Some(club) = self.candidates[i].bidder
                && self.rng.unit() < 0.3
            {
                self.outbid(i, club);
            }
        }
    }
    /// A club of similar strength that is after the same player.
    fn competitor(&mut self, p: &Player, from: Option<usize>) -> Option<usize> {
        let roll = self.rng.unit();
        let club = self.club();
        let interest = p.overall() - club.level + if club.pro { 2. } else { 0. };
        if roll > (0.12 + interest * 0.07).clamp(0., 0.55) {
            return None;
        }
        let fits: Vec<usize> = (0..self.teams.len())
            .filter(|&i| {
                i != self.manager
                    && Some(i) != from
                    && self.teams[i].nation == club.nation
                    && (self.teams[i].level - p.overall()).abs() < 3.5
                    && self.teams[i].players.len() < LARGEST
            })
            .collect();
        (!fits.is_empty()).then(|| fits[self.rng.pick(fits.len())])
    }
    fn complete(&mut self, index: usize, terms: Terms) {
        self.note_eleven();
        let c = self.candidates.remove(index);
        let mut p = c.player;
        if let Some(club) = c.from {
            let Some(i) = self.teams[club].index(p.id) else {
                return;
            };
            p = self.teams[club].players.remove(i);
            let mut free = std::mem::take(&mut self.free);
            self.teams[club].fill(&mut free, &mut self.rng, &mut self.serial);
            self.free = free;
        } else {
            self.free.retain(|q| q.id != p.id);
        }
        self.note_fee(Mark::Signing, p.full_name(), c.from, terms.fee);
        self.pay(-terms.fee, |b| &mut b.signings);
        self.board.spend(terms.fee);
        p.wage = terms.wage;
        p.until = self.year + terms.years;
        p.promise = terms.role;
        p.share = [0.2, 0.5, 0.8][usize::from(terms.role.min(2))];
        p.morale = 68.;
        p.dev = Default::default();
        self.tell(News::Joined {
            name: p.full_name(),
            from: c.from,
        });
        self.teams[self.manager].players.push(p);
        self.refresh_live();
    }
    /// Say goodbye to a player of the managed club.
    pub fn release(&mut self, id: u32) -> bool {
        let t = &self.teams[self.manager];
        let Some(i) = t.index(id) else {
            return false;
        };
        if self.live.time != 0 || t.players.len() <= SMALLEST {
            return false;
        }
        self.note_eleven();
        let mut p = self.teams[self.manager].players.remove(i);
        // Professionals are paid off for part of the remaining contract.
        if self.club().pro {
            let weeks = 34 * p.until.saturating_sub(self.year) as i32;
            self.pay(-(p.wage * weeks / 3), |b| &mut b.wages);
        }
        p.wage = 0;
        self.free.push(p);
        self.keep_playable();
        self.refresh_live();
        true
    }
    /// Move a managed player to another club.
    pub(crate) fn sell(&mut self, id: u32, club: usize, fee: i32) {
        self.note_eleven();
        let Some(i) = self.teams[self.manager].index(id) else {
            return;
        };
        let mut p = self.teams[self.manager].players.remove(i);
        self.tell(News::Left {
            name: p.full_name(),
            club,
        });
        self.note_fee(Mark::Sale, p.full_name(), Some(club), fee);
        p.wage = 0;
        p.promise = 0;
        p.leaving = false;
        self.remember_player(&p, false);
        self.note_poaching(club);
        self.teams[club].players.push(p);
        self.pay(fee, |b| &mut b.sales);
        // Most of a fee may be spent again.
        self.board.spend(-(fee / 10 * 7));
        self.keep_playable();
        self.refresh_live();
    }
    /// A better club that would take this player, if any.
    pub(crate) fn suitor(&mut self, p: &Player) -> Option<usize> {
        let level = self.club().level;
        let mut fits: Vec<usize> = (0..self.teams.len())
            .filter(|&i| {
                let t = &self.teams[i];
                i != self.manager
                    && t.level > level + 1.
                    && (worth(p) - t.level).abs() < 4.
                    && (t.nation == self.club().nation || t.tier == 5 && p.overall() > 80.)
            })
            .collect();
        self.rng.shuffle(&mut fits);
        fits.first().copied()
    }
    pub(crate) fn wants_away(&self, p: &Player) -> f32 {
        let gap = worth(p) - self.club().level;
        let base =
            0.03 + (gap - 1.5).max(0.) * 0.05 + (gap + 1.).clamp(0., 1.) * 0.08 * self.glory / 100.;
        base * if p.is(Trait::Loyal) {
            0.35
        } else if p.is(Trait::Ambitious) {
            1.8
        } else {
            1.
        } * (1.5 - p.morale / 100.)
    }
}
