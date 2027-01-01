//! One connected world: six German divisions, five foreign top flights, one calendar.
use crate::{
    europe::Europe,
    grounds::{Facility, Grounds},
    model::{Game, Player, ResultLine, Rng, Role, Team},
    pitch::{Match, Stat},
    training::{DRILLS, Drill, Week},
};
use serde::{Deserialize, Serialize};

pub const TIERS: usize = 6;
pub const DAYS: usize = 34;
/// Clubs per division, bottom to top in Germany, then the foreign first divisions.
pub const SIZES: [usize; 11] = [12, 12, 14, 16, 18, 18, 18, 18, 18, 18, 18];
pub const GERMANS: usize = 90;
/// Clubs moving between neighbouring German divisions.
pub const MOVERS: usize = 2;

/// Typical overall rating of a squad in each division.
pub fn tier_level(tier: usize) -> f32 {
    [58., 63., 68., 73., 78., 83.][tier.min(5)]
}
pub fn fair_price(tier: usize) -> i32 {
    [5, 6, 8, 14, 26, 36][tier.min(5)]
}
pub fn usual_crowd(tier: usize) -> f32 {
    [170., 300., 650., 2600., 19000., 41000.][tier.min(5)]
}
pub fn squad_size(tier: usize) -> usize {
    [20, 20, 21, 23, 25, 25][tier.min(5)]
}
/// Positions a complete squad needs, in the order they are filled.
pub const NEEDS: [(Role, usize); 8] = [
    (Role::Keeper, 2),
    (Role::CentreBack, 4),
    (Role::LeftBack, 2),
    (Role::RightBack, 2),
    (Role::CentreMid, 4),
    (Role::LeftMid, 2),
    (Role::RightMid, 2),
    (Role::Striker, 3),
];
pub fn division_tier(division: usize) -> usize {
    division.min(5)
}
pub fn division_country(division: usize) -> usize {
    division.saturating_sub(5)
}
pub fn division_name(division: usize) -> &'static str {
    if division < TIERS {
        &crate::text::names().leagues[division]
    } else {
        tr!(crate::europe::COUNTRIES[division_country(division)])
    }
}

/// Everything needed to create, repeat or share a career.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Start {
    pub seed: u32,
    pub club: usize,
    pub level: Difficulty,
    pub challenge: crate::legacy::Challenge,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Difficulty {
    Relaxed,
    #[default]
    Normal,
    Demanding,
}
// Letters and digits that are hard to confuse when read aloud or copied by hand.
const DIGITS: &[u8; 32] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
pub fn code(seed: u32) -> String {
    let mut text = String::new();
    for i in 0..7 {
        if i == 4 {
            text.push('-');
        }
        text.push(DIGITS[(seed >> (5 * (6 - i))) as usize & 31] as char);
    }
    text
}
pub fn decode(text: &str) -> Option<u32> {
    let mut seed = 0_u64;
    let mut count = 0;
    for c in text.chars().filter(|c| c.is_alphanumeric()) {
        let digit = DIGITS
            .iter()
            .position(|&d| d == c.to_ascii_uppercase() as u8)?;
        seed = seed * 32 + digit as u64;
        count += 1;
    }
    (count == 7).then(|| u32::try_from(seed).ok()).flatten()
}
pub fn random_seed() -> u32 {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(1, |d| d.as_nanos() as u64);
    Rng(now).next()
}

/// Smaller divisions take a longer winter break, so everybody finishes together.
pub fn round_on(size: usize, day: usize) -> Option<usize> {
    let half = size - 1;
    if day < half {
        Some(day)
    } else if day >= DAYS - half {
        Some(day + 2 * half - DAYS)
    } else {
        None
    }
}
#[cfg(test)]
pub fn day_of(size: usize, round: usize) -> usize {
    let half = size - 1;
    if round < half {
        round
    } else {
        round + DAYS - 2 * half
    }
}
pub fn pairings(ids: &[usize], round: usize) -> Vec<[usize; 2]> {
    let mut ids = ids.to_vec();
    let n = ids.len();
    let leg = n - 1;
    ids[1..].rotate_right(round % leg);
    (0..n / 2)
        .map(|k| {
            let mut pair = [ids[k], ids[leg - k]];
            let turned = if k == 0 {
                round % leg % 2 == 1
            } else {
                k % 2 == 1
            };
            if turned ^ (round >= leg) {
                pair.reverse()
            }
            pair
        })
        .collect()
}
/// Matches of one slot in the calendar, with the division they count for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Contest {
    League(usize),
    Europe,
    Cup,
}

impl Game {
    /// Fixtures of one division in one of its rounds.
    pub fn fixtures(&self, division: usize, round: usize) -> Vec<[usize; 2]> {
        pairings(&self.divisions[division], round)
    }
}
impl Team {
    pub fn found(r: &mut Rng, nation: usize, tier: usize, wealth: f32, serial: &mut u32) -> Self {
        let mut t = Team {
            nation,
            wealth,
            shape: r.pick(3),
            plan: 1,
            press: 1,
            ..Default::default()
        };
        t.enter(tier);
        t.price = fair_price(tier);
        t.grounds = crate::grounds::Grounds::usual(tier);
        t.money = crate::club::reserve(tier, wealth);
        for (role, count) in NEEDS {
            for i in 0..count {
                let age = 18 + r.pick(17) as u8;
                // The first choice is better than the reserve.
                // Keepers mature late and stay long, so they are a little stronger.
                let mature = if role == Role::Keeper { 1.6 } else { 0. };
                let level =
                    t.level + 2.2 + mature - i as f32 * 1.6 / count as f32 * 2. + r.normal() * 2.6;
                t.players
                    .push(newcomer(r, nation, role, age, level, serial));
            }
        }
        while t.players.len() < squad_size(tier) {
            let role = NEEDS[r.pick(NEEDS.len() - 1) + 1].0;
            let age = 17 + r.pick(4) as u8;
            let level = t.level - 6. + r.normal() * 3.;
            t.players
                .push(newcomer(r, nation, role, age, level, serial));
        }
        t
    }
    /// Adopt the working conditions of a division.
    pub fn enter(&mut self, tier: usize) {
        // Tickets keep their relation to what is usual in the new division.
        let share = self.price as f32 / fair_price(self.tier) as f32;
        self.price = ((fair_price(tier) as f32 * share).round() as i32).max(1);
        self.tier = tier;
        self.pro = tier >= 4;
        self.refresh_level();
    }
    pub fn refresh_level(&mut self) {
        self.level = tier_level(self.tier) + 4.8 * self.wealth;
    }
}
/// A player of a given strength and age with a plausible amount of talent left.
pub fn newcomer(
    r: &mut Rng,
    nation: usize,
    role: Role,
    age: u8,
    level: f32,
    serial: &mut u32,
) -> Player {
    let years = (27. - f32::from(age)).max(0.);
    let late = if role == Role::Keeper { 0.6 } else { 1. };
    let growth = years * (1.1 + 0.45 * r.normal()).max(0.) * late;
    let mut p = Player::create(
        r,
        nation,
        role,
        age,
        level.clamp(38., 96.),
        (level + growth).clamp(40., 98.),
    );
    *serial += 1;
    p.id = *serial;
    p.known = 0.25 + (f32::from(age) - 17.).max(0.) * 0.07;
    p
}

/// Which club starts in which division. The first thing a world code decides.
pub fn pyramid(seed: u32) -> (Rng, Vec<Vec<usize>>) {
    let mut r = Rng(u64::from(seed) * 2654435761 + 97);
    for _ in 0..4 {
        r.next();
    }
    // Villages and towns are shuffled within their half of the pyramid.
    let mut villages: Vec<usize> = (1..38).collect();
    let mut towns: Vec<usize> = (38..GERMANS).collect();
    r.shuffle(&mut villages);
    r.shuffle(&mut towns);
    villages.insert(0, 0);
    let order: Vec<usize> = villages.into_iter().chain(towns).collect();
    let mut divisions = vec![];
    let mut at = 0;
    for size in &SIZES[..TIERS] {
        divisions.push(order[at..at + size].to_vec());
        at += size;
    }
    for country in 0..5 {
        divisions.push((0..18).map(|i| GERMANS + country * 18 + i).collect());
    }
    (r, divisions)
}
impl Game {
    pub fn create(start: Start) -> Self {
        let (mut r, divisions) = pyramid(start.seed);
        let mut serial = 0;
        let mut teams = vec![Team::default(); GERMANS + 90];
        for (d, ids) in divisions.iter().enumerate() {
            let n = ids.len() as f32;
            let mut rank: Vec<usize> = (0..ids.len()).collect();
            r.shuffle(&mut rank);
            for (i, &id) in ids.iter().enumerate() {
                // Even steps from weak to strong, so that every division has favourites.
                let mut wealth = (rank[i] as f32 / (n - 1.) * 2. - 1.) * 0.95 + r.normal() * 0.08;
                if id == 0 {
                    wealth = -0.35;
                }
                teams[id] = Team::found(
                    &mut r,
                    division_country(d),
                    division_tier(d),
                    wealth,
                    &mut serial,
                );
            }
        }
        let tables: Vec<Vec<usize>> = divisions[5..]
            .iter()
            .map(|ids| {
                let mut ids = ids.clone();
                ids.sort_by(|&a, &b| teams[b].level.total_cmp(&teams[a].level));
                ids
            })
            .collect();
        let manager = start.club.min(teams.len() - 1);
        teams[manager].shape = 0;
        teams[manager].delegate = true;
        let live = Match::new([0, 1], &teams, 0, false);
        let mut g = Self {
            start,
            rng: r,
            serial,
            progress: vec![],
            history: vec![vec![]; divisions.len()],
            teams,
            divisions,
            europe: Europe::from_tables(&tables),
            year: 2026,
            day: 0,
            midweek: false,
            live,
            manager,
            report: Default::default(),
            reports: vec![],
            planned: None,
            chosen: vec![],
            chronicle: vec![],
            hints: vec![],
            assist: true,
            training_due: false,
            alpha: 15,
            speed: 3,
            books: Default::default(),
            books_closed: Default::default(),
            ban_on_transfers: false,
            free: vec![],
            candidates: vec![],
            tipped: vec![],
            gossip: vec![],
            alumni: vec![],
            window_known: false,
            news: vec![],
            cards: vec![],
            board: crate::board::Board {
                trust: 62.,
                ..Default::default()
            },
            fame: 0.,
            stations: vec![crate::board::Station {
                club: manager,
                since: 2026,
                until: None,
                sacked: false,
            }],
            dismissed: None,
            warned_of_debt: false,
            cup: Default::default(),
            glory: 0.,
            coaches: vec![],
            regions: vec![0; GERMANS + 90],
            habits: vec![],
            tales: Default::default(),
            memory: Default::default(),
            quest: Default::default(),
            ended: None,
        };
        for ids in &g.divisions {
            // Everybody has at least one neighbour in the division.
            for (i, &id) in ids.iter().enumerate() {
                g.regions[id] = (g.teams[id].nation * 10 + i / 2 % 7) as u8;
            }
        }
        g.hire_everyone();
        g.cup = crate::cup::Cup::new(&g.divisions, &mut g.rng);
        g.teams[manager].sign_all(g.year);
        g.fame = g.club().standing() + 3.;
        g.rival_recruiting();
        g.plan_season();
        g.scout();
        g.open();
        g.prepare_week();
        g
    }
    /// The suggested first career: SV Eichenau in a fixed world.
    pub fn new() -> Self {
        Self::create(Start {
            seed: 36823,
            club: 0,
            level: Difficulty::Normal,
            challenge: Default::default(),
        })
    }
    pub fn professional(nation: usize, slot: usize) -> Self {
        let mut start = Start {
            seed: 4627,
            club: GERMANS + 18 * nation.saturating_sub(1) + slot,
            level: Difficulty::Normal,
            challenge: Default::default(),
        };
        if nation == 0 {
            start.club = Self::create(start).divisions[5][slot];
        }
        Self::create(start)
    }
    pub fn division_of(&self, club: usize) -> usize {
        self.divisions
            .iter()
            .position(|v| v.contains(&club))
            .expect("every club plays in a division")
    }
    pub fn league(&self) -> usize {
        self.division_of(self.manager)
    }
    pub fn round(&self) -> Option<usize> {
        round_on(self.divisions[self.league()].len(), self.day)
    }
    pub fn midweek_round(&self) -> Option<usize> {
        crate::europe::MIDWEEK.iter().position(|&d| d == self.day)
    }
    pub fn continental(&self) -> bool {
        self.midweek && self.midweek_round().is_some()
    }
    /// Matches between this league day and the next one.
    fn midweek_pairs(&self) -> Vec<[usize; 2]> {
        if let Some(k) = self.midweek_round() {
            self.europe.pairs(k)
        } else if let Some(pairs) = self.cup_round().and_then(|k| self.cup.pairs.get(k)) {
            pairs.clone()
        } else {
            vec![]
        }
    }
    /// A number that grows with every slot of the season.
    pub fn slot_id(&self) -> usize {
        self.day * 2 + usize::from(self.midweek)
    }
    pub fn last_day(&self) -> bool {
        self.day + 1 == DAYS && !self.midweek
    }
    pub fn slate(&self) -> Vec<(Contest, [usize; 2])> {
        if self.midweek {
            let contest = if self.continental() {
                Contest::Europe
            } else {
                Contest::Cup
            };
            return self
                .midweek_pairs()
                .into_iter()
                .map(|p| (contest, p))
                .collect();
        }
        self.divisions
            .iter()
            .enumerate()
            .filter_map(|(d, ids)| Some((d, pairings(ids, round_on(ids.len(), self.day)?))))
            .flat_map(|(d, pairs)| pairs.into_iter().map(move |p| (Contest::League(d), p)))
            .collect()
    }
    /// Days until a club's next training block ends.
    pub fn gap(&self, id: usize) -> usize {
        if self.midweek {
            4
        } else if self.midweek_pairs().iter().any(|p| p.contains(&id)) {
            3
        } else {
            7
        }
    }
    pub fn fixture(&self, ids: [usize; 2]) -> Match {
        let seed = (u64::from(self.start.seed) << 20)
            ^ ((self.year * 100000 + self.slot_id() * 200 + ids[0]) as u64);
        let mut m = Match::new(ids, &self.teams, seed, self.teams[ids[0]].tier > 0);
        m.european = self.continental();
        m.minds = [0, 1].map(|s| self.mind(ids[s], ids[1 - s], s == 0));
        for s in 0..2 {
            if let Some(mind) = m.minds[s] {
                m.tactics[s] = mind.start;
            }
        }
        if ids.contains(&self.manager) {
            m.habits = self.habits.clone();
        }
        if self.midweek && self.cup_round().is_some() {
            self.cup_crowd(&mut m);
        } else if !self.midweek && self.derby(ids) {
            m.crowd = m.crowd * 13 / 10;
            m.support *= 1.1;
        }
        if !(self.midweek && self.cup_round() == Some(6)) {
            m.crowd = m.crowd.min(self.teams[ids[0]].grounds.capacity());
        }
        m.sync(&self.teams);
        m.reset();
        if self.midweek && self.midweek_round() == Some(16) {
            m.support = 0.; // The final is played on neutral ground.
        }
        m
    }
    fn open(&mut self) -> bool {
        let ids = self
            .slate()
            .into_iter()
            .find(|(_, p)| p.contains(&self.manager));
        if let Some((_, ids)) = ids {
            for id in ids {
                self.teams[id].number_shirts();
            }
            self.live = self.fixture(ids);
        }
        ids.is_some()
    }
    /// Rebuild the coming match after the squad has changed.
    pub fn refresh_live(&mut self) {
        if self.live.time != 0 {
            return;
        }
        // Keep the chosen eleven where the players are still there.
        let side = self.side();
        let chosen = std::mem::take(&mut self.chosen);
        self.teams[self.manager].number_shirts();
        self.live = self.fixture(self.live.ids);
        if chosen.len() == 11 {
            let t = &self.teams[self.manager];
            for (slot, id) in chosen.iter().enumerate() {
                if let Some(p) = t.index(*id)
                    && t.players[p].available()
                    && self.live.line[side][slot] != p
                {
                    self.live.swap(side, slot, p, &self.teams);
                }
            }
        }
    }
    /// Remember who should start before the squad changes.
    pub(crate) fn note_eleven(&mut self) {
        let t = &self.teams[self.manager];
        self.chosen = self.live.line[self.side()]
            .iter()
            .filter_map(|&p| t.players.get(p).map(|p| p.id))
            .collect();
    }
    /// Count the finished match and play everything else in this slot.
    pub fn settle(&mut self) {
        if self.live.time != 5400 || self.training_due || self.ended.is_some() {
            return;
        }
        self.add_report();
        self.note_habits();
        self.note_duel();
        self.note_match();
        self.training_due = true;
        self.play_slot(true);
        self.note_final();
    }
    fn play_slot(&mut self, managed: bool) {
        let slate = self.slate();
        let own = managed.then_some(self.live.ids);
        let pairs: Vec<_> = slate
            .iter()
            .map(|(_, ids)| *ids)
            .filter(|&ids| Some(ids) != own)
            .collect();
        let mut played = self.simulate(&pairs).into_iter();
        let mut lines = vec![vec![]; self.divisions.len()];
        let mut europe = vec![];
        let mut elevens = vec![];
        let mut stats: Vec<Option<Vec<Stat>>> = vec![None; self.teams.len()];
        for (contest, ids) in slate {
            let m = if Some(ids) == own {
                self.live.clone()
            } else {
                played.next().expect("one result per fixture")
            };
            self.record(&m, contest);
            let line = ResultLine {
                ids,
                score: m.score,
            };
            match contest {
                Contest::League(d) => lines[d].push(line),
                Contest::Europe | Contest::Cup => {
                    europe.push(line);
                    elevens.push(m.line);
                }
            }
            let [home, away] = m.stats;
            stats[ids[0]] = Some(home);
            stats[ids[1]] = Some(away);
        }
        if self.midweek && !self.continental() {
            self.cup_record(europe, &elevens);
        } else if self.midweek {
            self.europe.record(europe, &self.teams, self.year, &elevens);
        }
        for (d, line) in lines.into_iter().enumerate() {
            if !line.is_empty() {
                self.history[d].push(line);
            }
        }
        self.train_clubs(stats, managed);
    }
    /// Finish the week for every club, playing or not. A managed match waits for its plan.
    fn train_clubs(&mut self, mut stats: Vec<Option<Vec<Stat>>>, managed: bool) {
        for id in 0..self.teams.len() {
            if id == self.manager && managed || self.midweek && stats[id].is_none() {
                continue;
            }
            let days = self.gap(id);
            let away = self.midweek && self.live.ids[1] == id;
            let t = &mut self.teams[id];
            let plan = if id == self.manager {
                self.planned.unwrap_or(t.training)
            } else {
                rotation(t.blocks, days)
            };
            let stats = stats[id].take().unwrap_or_else(|| t.rested());
            t.train(plan, &stats, days, away, &mut self.rng);
        }
    }
    fn simulate(&self, pairs: &[[usize; 2]]) -> Vec<Match> {
        let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
        let size = pairs.len().div_ceil(cores).max(1);
        std::thread::scope(|scope| {
            let jobs: Vec<_> = pairs
                .chunks(size)
                .map(|part| {
                    scope.spawn(move || {
                        part.iter()
                            .map(|&ids| {
                                let mut m = self.fixture(ids);
                                m.until(5400, &self.teams, None);
                                m
                            })
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            jobs.into_iter()
                .flat_map(|j| j.join().expect("a match simulation finished"))
                .collect()
        })
    }
    fn record(&mut self, m: &Match, contest: Contest) {
        let league = matches!(contest, Contest::League(_));
        for side in 0..2 {
            let t = &mut self.teams[m.ids[side]];
            let (a, b) = (m.score[side], m.score[1 - side]);
            if league {
                t.gf += a;
                t.ga += b;
                match a.cmp(&b) {
                    std::cmp::Ordering::Greater => {
                        t.points += 3;
                        t.wins += 1
                    }
                    std::cmp::Ordering::Equal => {
                        t.points += 1;
                        t.draws += 1
                    }
                    std::cmp::Ordering::Less => t.losses += 1,
                }
            }
            let care = Grounds::care(t.grounds.level(Facility::Medical));
            let leader = t.players.iter().any(|p| p.is(crate::life::Trait::Leader));
            for (p, s) in t.players.iter_mut().zip(&m.stats[side]) {
                p.ban = p.ban.saturating_sub(1);
                p.games += u16::from(s.seconds > 0);
                p.goals += s.goals;
                if !league {
                    p.euro_goals += s.goals;
                }
                p.yellow += s.yellow;
                if s.sent {
                    p.red += 1;
                    p.ban = if s.yellow == 2 { 1 } else { 2 }
                } else if s.yellow > 0 && p.yellow % 5 == 0 {
                    p.ban = 1
                }
                if s.hurt && p.injury.is_none() {
                    p.injury = Some(crate::life::Injury::draw(&mut self.rng).treated(care));
                }
                p.cheer(
                    (a - b).signum() as f32 * if a < b && leader { 1.2 } else { 2. }
                        + if s.goals > 0 { 2. } else { 0. },
                );
            }
        }
        if m.ids.contains(&self.manager) {
            self.book_match(m, contest == Contest::Europe);
        }
    }
    /// Complete the training week and move on to the managed club's next match.
    pub fn next(&mut self) {
        if self.live.time != 5400 || !self.training_due || self.ended.is_some() {
            return;
        }
        self.finish_week();
        self.forward();
        self.prepare_week();
    }
    /// A new manager joins on any day of the season.
    pub(crate) fn reopen(&mut self, played: bool) {
        if played {
            self.forward();
        } else if !self.open() {
            self.play_slot(false);
            self.forward();
        }
        self.prepare_week();
    }
    fn forward(&mut self) {
        loop {
            self.weekly();
            if !self.midweek && !self.midweek_pairs().is_empty() {
                self.switch_competition();
                self.midweek = true;
            } else {
                if self.midweek {
                    self.switch_competition();
                    self.midweek = false;
                }
                self.day += 1;
                if self.day == DAYS {
                    self.rollover();
                }
            }
            if self.open() {
                break;
            }
            self.play_slot(false);
        }
    }
    pub(crate) fn finish_week(&mut self) {
        use crate::analysis::Progress;
        let side = self.side();
        let plan = self.week();
        let days = self.gap(self.manager);
        let travel = self.midweek && side == 1;
        self.progress.push(Progress {
            year: self.year,
            game: self.day + 1,
            players: self
                .club()
                .players
                .iter()
                .map(|p| (p.id, Progress::sample(p)))
                .collect(),
        });
        if self.progress.len() > 52 {
            self.progress.remove(0);
        }
        let t = &mut self.teams[self.manager];
        t.train(plan, &self.live.stats[side], days, travel, &mut self.rng);
        self.training_due = false;
        self.planned = None;
    }
    fn weekly(&mut self) {
        if !self.midweek {
            self.book_week();
            self.board_week();
        }
    }
    /// A series of titles wakes the competition: the strongest rival finds a backer.
    fn challenge_champion(&mut self, table: &[usize]) {
        let row = (self.chronicle.iter().rev())
            .take_while(|c| {
                c.club == self.manager && c.place == 1 && division_tier(c.division) == TIERS - 1
            })
            .count();
        if row < 2 {
            return;
        }
        let limit = 2.1;
        let rival = (table.iter().copied())
            .find(|&id| id != self.manager && self.teams[id].wealth < limit - 0.4);
        if let Some(club) = rival {
            let t = &mut self.teams[club];
            t.wealth = (t.wealth.max(0.8) + 0.5).min(limit);
            self.tell(crate::week::News::Backer { club });
        }
    }
    fn rollover(&mut self) {
        let tables: Vec<Vec<usize>> = (0..self.divisions.len()).map(|d| self.table(d)).collect();
        let mut report = Report {
            year: self.year,
            champions: tables.iter().map(|t| t[0]).collect(),
            europe: self.europe.winners.first().copied(),
            ..Default::default()
        };
        let division = self.league();
        let place = tables[division]
            .iter()
            .position(|&id| id == self.manager)
            .expect("the managed club is in its table");
        let size = tables[division].len();
        self.chronicle.push(Chapter {
            year: self.year,
            club: self.manager,
            division,
            place: place + 1,
            points: self.club().points,
            champions: report.champions.clone(),
            europe: report.europe,
            cup: self.cup.winner(),
            cup_round: self.cup.progress(self.manager),
            scorer: self
                .club()
                .players
                .iter()
                .max_by_key(|p| p.goals)
                .filter(|p| p.goals > 0)
                .map(|p| (p.full_name(), p.goals)),
            target: self.board.place(),
            outcome: if place == 0 {
                Outcome::Champion
            } else if division < TIERS - 1 && place < MOVERS {
                Outcome::Promoted
            } else if (1..TIERS).contains(&division) && place >= size - MOVERS {
                Outcome::Relegated
            } else {
                Outcome::Stayed
            },
        });
        self.note_season();
        self.judge_season();
        self.season_verdict(place + 1, size);
        // Lasting club strength follows results, but slowly drifts back to normal.
        for table in &tables {
            let n = table.len() as f32 - 1.;
            for (place, &id) in table.iter().enumerate() {
                // A manager who stays shapes a club more than the usual ups and downs.
                let weight = if id == self.manager { 0.35 } else { 0.1 };
                let t = &mut self.teams[id];
                t.wealth = (t.wealth * 0.93 + weight * (1. - 2. * place as f32 / n))
                    .clamp(-1.3, t.wealth.max(1.3));
            }
        }
        self.challenge_champion(&tables[division]);
        for d in 0..TIERS - 1 {
            let up = tables[d][..MOVERS].to_vec();
            let down = tables[d + 1][tables[d + 1].len() - MOVERS..].to_vec();
            self.divisions[d].retain(|id| !up.contains(id));
            self.divisions[d + 1].retain(|id| !down.contains(id));
            self.divisions[d].extend(&down);
            self.divisions[d + 1].extend(&up);
            for &id in &up {
                // The manager's work does not start from scratch after a promotion.
                let (loss, least) = if id == self.manager {
                    (0.6, -0.3)
                } else {
                    (0.75, -0.5)
                };
                self.teams[id].wealth = (self.teams[id].wealth - loss).max(least);
            }
            for &id in &down {
                self.teams[id].wealth = (self.teams[id].wealth + 0.75).min(1.1);
            }
            report.up.push(up);
            report.down.push(down);
        }
        let mut promoted = None;
        for (d, ids) in self.divisions.iter().enumerate() {
            for &id in ids {
                let tier = division_tier(d);
                let old = self.teams[id].tier;
                self.teams[id].leave(self.year, id, old);
                self.teams[id].enter(tier);
                if id != self.manager {
                    self.teams[id].grounds.follow(tier);
                } else if tier > old {
                    promoted = Some(tier);
                }
            }
        }
        if let Some(tier) = promoted {
            self.welcome(tier);
        }
        self.report = report;
        self.europe = Europe::from_tables(&tables[5..]);
        self.cup = crate::cup::Cup::new(&self.divisions, &mut self.rng);
        self.day = 0;
        self.year += 1;
        for h in &mut self.history {
            h.clear();
        }
        self.reports.clear();
        self.planned = None;
        self.coach_summer(&tables);
        self.rival_recruiting();
        self.plan_season();
        self.summer();
        self.alumni_summer();
        self.plan_season();
    }
}
impl Team {
    fn leave(&mut self, year: usize, id: usize, tier: usize) {
        self.gf = 0;
        self.ga = 0;
        self.points = 0;
        self.wins = 0;
        self.draws = 0;
        self.losses = 0;
        for p in &mut self.players {
            p.birthday(year, id, tier);
        }
    }
    fn rested(&self) -> Vec<Stat> {
        self.players
            .iter()
            .map(|p| Stat {
                fit: p.fitness,
                start: p.fitness,
                ..Default::default()
            })
            .collect()
    }
}
/// A varied programme for clubs without a human coach, and the assistant's proposal.
pub fn rotation(block: usize, days: usize) -> Week {
    if days <= 4 {
        return Week([Drill::Recovery, Drill::Technique]);
    }
    let first = [
        Drill::Technique,
        Drill::Defence,
        Drill::Endurance,
        Drill::Finishing,
        Drill::Transition,
        Drill::Technique,
        Drill::Sprint,
        Drill::Finishing,
        Drill::Strength,
        Drill::SetPieces,
    ];
    let second = [
        Drill::Passing,
        Drill::Defence,
        Drill::Finishing,
        Drill::Technique,
    ];
    debug_assert!(first.iter().all(|d| DRILLS.contains(d)));
    let drill = first[block % 10];
    let other = second[block % 4];
    // The same session twice a week would bore everybody.
    let other = if drill == other {
        second[(block + 1) % 4]
    } else {
        other
    };
    Week([drill, other])
}
/// One season in the career book.
#[derive(Clone, Serialize, Deserialize)]
pub struct Chapter {
    pub year: usize,
    pub club: usize,
    pub division: usize,
    pub place: usize,
    pub points: i32,
    /// Place agreed with the board.
    pub target: usize,
    /// Champions of all divisions and the European winner.
    pub champions: Vec<usize>,
    pub europe: Option<usize>,
    /// Winner of the national cup, and the round the manager reached in it.
    pub cup: Option<usize>,
    pub cup_round: Option<(usize, bool)>,
    /// Most goals for the managed club: name and number.
    pub scorer: Option<(String, u16)>,
    pub outcome: Outcome,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    Champion,
    Promoted,
    Relegated,
    Stayed,
}
/// What the previous season decided.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Report {
    pub year: usize,
    pub champions: Vec<usize>,
    pub europe: Option<usize>,
    pub up: Vec<Vec<usize>>,
    pub down: Vec<Vec<usize>>,
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn codes_survive_copying() {
        for seed in [0, 1, 36823, 4627, u32::MAX, 987654321] {
            assert_eq!(decode(&code(seed)), Some(seed));
            assert_eq!(
                decode(&code(seed).to_lowercase().replace('-', " ")),
                Some(seed)
            );
        }
        assert_eq!(decode("ABC"), None);
        assert_eq!(decode("9999-999"), None);
    }
    #[test]
    fn every_division_plays_a_full_double_round() {
        for size in [12, 14, 16, 18] {
            let days: Vec<_> = (0..DAYS).filter_map(|d| round_on(size, d)).collect();
            assert_eq!(days, (0..2 * (size - 1)).collect::<Vec<_>>());
            assert!((0..2 * (size - 1)).all(|k| round_on(size, day_of(size, k)) == Some(k)));
            assert_eq!(round_on(size, DAYS - 1), Some(2 * size - 3));
            let ids: Vec<_> = (0..size).collect();
            let mut met = std::collections::BTreeSet::new();
            for round in days {
                for pair in pairings(&ids, round) {
                    assert!(met.insert(pair));
                }
            }
            assert_eq!(met.len(), size * (size - 1));
        }
    }
    #[test]
    fn worlds_differ_and_repeat() {
        let make = |seed| {
            Game::create(Start {
                seed,
                club: 0,
                level: Difficulty::Normal,
                challenge: Default::default(),
            })
        };
        let names = |g: &Game| {
            g.teams
                .iter()
                .flat_map(|t| t.players.iter().map(|p| p.full_name()))
                .collect::<Vec<_>>()
        };
        let (a, b, c) = (make(1), make(1), make(2));
        assert_eq!(names(&a), names(&b));
        assert_ne!(names(&a), names(&c));
        assert_ne!(a.divisions, c.divisions);
        assert_eq!(a.division_of(0), 0);
        for (d, ids) in a.divisions.iter().enumerate() {
            assert_eq!(ids.len(), SIZES[d]);
            let mean = ids
                .iter()
                .flat_map(|&i| &a.teams[i].players)
                .map(|p| p.overall())
                .sum::<f32>()
                / ids.iter().map(|&i| a.teams[i].players.len()).sum::<usize>() as f32;
            assert!(
                (mean - tier_level(division_tier(d))).abs() < 3.,
                "{d}: {mean}"
            );
        }
    }
}
