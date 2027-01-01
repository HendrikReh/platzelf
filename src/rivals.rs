//! The people in the other dugout: styles, changes during a match and long memories.
use crate::{
    model::{Game, Rng, Team},
    pitch::Match,
    week::News,
};
use serde::{Deserialize, Serialize};

/// What a team is told to do: formation, playing style and pressing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tactics {
    pub shape: usize,
    pub plan: usize,
    pub press: usize,
}
/// Quality of own chances and of those conceded, by playing style. Whoever attacks with
/// many players meets a crowded box and leaves space behind.
const CREATED: [f32; 3] = [1.75, 1., 0.74];
const CONCEDED: [f32; 3] = [0.55, 1., 1.34];
/// A high press that is played through leaves space behind.
const BEHIND: [f32; 3] = [0.92, 1., 1.13];
/// Formations differ slightly in what they create.
const FORM: [f32; 3] = [0.97, 1.01, 1.05];
const EDGE: f32 = 0.085;
/// Makes up for the caution of coaches who adapt.
const TEMPO: f32 = 1.11;

impl Tactics {
    pub fn text(self) -> String {
        format!(
            "{} · {} · {}",
            crate::model::SHAPES[self.shape],
            tr!(["tactics.defensive", "tactics.balanced", "tactics.attacking"][self.plan]),
            tr!(["heat.press_low", "heat.press_medium", "heat.press_high"][self.press])
        )
    }
    /// How well this setup suits the opponent's, from -3 to 3.
    /// Attack beats balance, balance beats a deep defence, defence and counters beat attack.
    /// Pressing works the same way. 4-4-2 beats 4-3-3 beats 3-5-2 beats 4-4-2.
    pub fn edge(self, other: Self) -> i32 {
        self.edges(other).iter().sum()
    }
    /// The same for formation, style and pressing one by one.
    pub fn edges(self, other: Self) -> [i32; 3] {
        let round = |x: usize, y: usize, step: usize| {
            i32::from((x + step) % 3 == y) - i32::from((y + step) % 3 == x)
        };
        [
            round(self.shape, other.shape, 1),
            round(self.plan, other.plan, 2),
            round(self.press, other.press, 2),
        ]
    }
    /// Factor on the quality of chances this side creates against the other.
    pub fn quality(self, other: Self) -> f32 {
        CREATED[self.plan]
            * FORM[self.shape]
            * CONCEDED[other.plan]
            * BEHIND[other.press]
            * (1. + EDGE * self.edge(other) as f32)
    }
}
impl From<&Team> for Tactics {
    fn from(t: &Team) -> Self {
        Self {
            shape: t.shape,
            plan: t.plan,
            press: t.press,
        }
    }
}
/// How a coach sees football.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Style {
    /// Ten behind the ball.
    Wall,
    /// Deep defence and quick breaks.
    Counter,
    #[default]
    Pragmatist,
    /// Patient build-up, saves energy without the ball.
    Passer,
    Presser,
    Attacker,
    /// A different plan for every opponent.
    Tinkerer,
}
pub const STYLES: [Style; 7] = [
    Style::Wall,
    Style::Counter,
    Style::Pragmatist,
    Style::Passer,
    Style::Presser,
    Style::Attacker,
    Style::Tinkerer,
];
impl Style {
    fn usual(self) -> [usize; 2] {
        match self {
            Self::Wall => [0, 0],
            Self::Counter => [0, 1],
            Self::Pragmatist | Self::Tinkerer => [1, 1],
            Self::Passer => [1, 0],
            Self::Presser => [1, 2],
            Self::Attacker => [2, 2],
        }
    }
    pub fn name(self) -> &'static str {
        tr!([
            "style.wall",
            "style.counter",
            "style.pragmatist",
            "style.passer",
            "style.presser",
            "style.attacker",
            "style.tinkerer",
        ][self as usize])
    }
    pub fn about(self) -> &'static str {
        tr!([
            "style.wall_about",
            "style.counter_about",
            "style.pragmatist_about",
            "style.passer_about",
            "style.presser_about",
            "style.attacker_about",
            "style.tinkerer_about",
        ][self as usize])
    }
}
/// A coach at work during one match.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Mind {
    pub style: Style,
    pub wits: f32,
    pub start: Tactics,
}
/// The manager's setups in recent matches with their weight in an opponent's preparation.
pub type Habits = Vec<(Tactics, f32)>;

/// How well opponents know this setup from recent matches, from 0 to 1.
pub fn familiarity(habits: &[(Tactics, f32)], t: Tactics) -> f32 {
    let seen: f32 = habits
        .iter()
        .map(|(h, weight)| {
            weight
                * (0.4 * f32::from(h.plan == t.plan)
                    + 0.3 * f32::from(h.press == t.press)
                    + 0.3 * f32::from(h.shape == t.shape))
        })
        .sum();
    ((seen - 0.5) / 0.5).clamp(0., 1.)
}
impl Match {
    /// Sides without a coach of their own follow their team's settings at once.
    pub fn sync(&mut self, teams: &[Team]) {
        for s in 0..2 {
            if self.minds[s].is_none() {
                self.tactics[s] = Tactics::from(&teams[self.ids[s]]);
                let wits = self.minds[1 - s].map_or(0., |m| 0.4 + 0.6 * m.wits);
                self.read[s] = familiarity(&self.habits, self.tactics[s]) * wits;
            }
        }
    }
    /// Factor on the quality of chances for one side.
    pub(crate) fn quality(&self, s: usize) -> f32 {
        TEMPO
            * self.tactics[s].quality(self.tactics[1 - s])
            * (1. - 0.13 * self.read[s])
            * (1. + 0.08 * self.read[1 - s])
    }
    /// Every few minutes the coaches look at the score and at their opponent.
    pub(crate) fn think(&mut self, teams: &[Team]) {
        for s in 0..2 {
            let Some(mind) = self.minds[s] else {
                continue;
            };
            let missing =
                |m: &Self, s: usize| m.line[s].iter().filter(|&&p| p == 99).count() as i32;
            let (own, other) = (missing(self, s), missing(self, 1 - s));
            let lead = self.score[s] - self.score[1 - s];
            let left = (5400 - self.time.min(5400)) / 60;
            let now = self.tactics[s];
            let mut want = mind.start;
            let patient = matches!(mind.style, Style::Wall | Style::Counter);
            let bold = matches!(mind.style, Style::Attacker | Style::Presser);
            // A clever coach answers what he sees after the break.
            let moment = matches!(self.time, 2700 | 3600 | 4200);
            if moment && self.rng.unit() < mind.wits * 0.75 {
                want = reply(self.tactics[1 - s], now, self.time == 2700);
            } else if self.time > 2700 {
                want = Tactics {
                    shape: now.shape,
                    ..want
                };
                if now.edge(self.tactics[1 - s]) > want.edge(self.tactics[1 - s]) {
                    want = now;
                }
            }
            if lead < 0 && (left <= if patient { 25 } else { 35 } || lead < -1 && left <= 50) {
                want.plan = (want.plan + 1).min(2);
                if left <= 20 {
                    want.plan = 2;
                    want.press = (want.press + 1).min(2);
                }
            } else if lead > 0 && left <= 25 && !bold {
                want.plan = want.plan.saturating_sub(1);
            } else if lead > 1 && left <= 40 {
                want.press = want.press.saturating_sub(1);
            }
            if own > other && lead >= 0 {
                want.plan = want.plan.saturating_sub(1);
            } else if other > own && lead <= 0 {
                want.plan = (want.plan + 1).min(2);
            }
            if want != now {
                self.tactics[s] = want;
                self.event(s, crate::pitch::Note::Switch(want), 0);
            }
        }
        self.sync(teams);
    }
}
/// The best answer to a setup that is not too far from the current one.
pub(crate) fn reply(to: Tactics, now: Tactics, half_time: bool) -> Tactics {
    let mut best = now;
    for shape in 0..3 {
        for plan in 0..3_usize {
            for press in 0..3 {
                let t = Tactics { shape, plan, press };
                if (half_time || shape == now.shape) && t.edge(to) > best.edge(to) {
                    best = t;
                }
            }
        }
    }
    best
}

/// A match against the manager that this coach has not forgotten.
#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Duel {
    pub year: usize,
    /// Goals of the manager's team first.
    pub score: [i32; 2],
    pub club: usize,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Coach {
    pub id: u32,
    pub name: String,
    pub face: u32,
    pub nation: usize,
    pub age: u8,
    pub style: Style,
    pub shape: usize,
    /// How well he prepares and reacts, from 0 to 1.
    pub wits: f32,
    pub fame: f32,
    pub club: Option<usize>,
    /// One of the few who cross the manager's path again and again.
    pub rival: bool,
    /// Wins of the manager, draws, wins of this coach.
    pub duels: [u16; 3],
    pub last: Option<Duel>,
    /// How much the two have on each other, from 0 to 100.
    pub heat: f32,
    /// Players he has taken from the manager.
    pub taken: u8,
    /// Once played for the manager.
    pub pupil: bool,
}
impl Coach {
    fn create(r: &mut Rng, nation: usize, fame: f32, id: u32) -> Self {
        let names = crate::text::names();
        let first = &names.first[nation];
        let last = &names.last[nation];
        Self {
            id,
            name: format!(
                "{} {}",
                first[r.pick(first.len())],
                last[r.pick(last.len())]
            ),
            face: r.next(),
            nation,
            age: 36 + r.pick(26) as u8,
            style: STYLES[r.pick(STYLES.len())],
            shape: r.pick(3),
            wits: (0.15 + fame * 0.005 + 0.25 * r.unit()).clamp(0., 0.95),
            fame,
            club: None,
            rival: false,
            duels: [0; 3],
            last: None,
            heat: 0.,
            taken: 0,
            pupil: false,
        }
    }
    /// A former player of the manager in his first job.
    pub(crate) fn pupil(
        r: &mut Rng,
        nation: usize,
        fame: f32,
        id: u32,
        name: String,
        face: u32,
    ) -> Self {
        Self {
            name,
            face,
            age: 37 + r.pick(5) as u8,
            heat: 30.,
            pupil: true,
            ..Self::create(r, nation, fame, id)
        }
    }
    /// What the coach still has on his mind before the next meeting.
    pub fn memory(&self) -> String {
        let Some(d) = self.last else {
            return tr!(if self.pupil {
                "memory.pupil"
            } else {
                "memory.first"
            })
            .into();
        };
        let score = format!("{}:{}", d.score[0], d.score[1]);
        let gap = d.score[0] - d.score[1];
        match gap {
            _ if self.taken > 0 && self.heat > 45. => tr!("memory.taken", n = self.taken),
            3.. => tr!("memory.revenge", score = score),
            1..=2 => tr!("memory.lost", score = score),
            0 => tr!("memory.draw", score = score),
            -2..=-1 => tr!("memory.won", score = score),
            _ => tr!("memory.laughs", score = score),
        }
    }
}
impl Game {
    /// What the manager can know about the opponent's plan. Before the match that is
    /// the usual setup of its coach, afterwards what happens on the pitch.
    pub fn scouted(&self) -> Option<Tactics> {
        let m = &self.live;
        let other = 1 - self.side();
        if m.time >= 300 {
            return Some(m.tactics[other]);
        }
        let c = self.coach_of(m.ids[other])?;
        let [plan, press] = c.style.usual();
        (c.style != Style::Tinkerer).then_some(Tactics {
            shape: c.shape,
            plan,
            press,
        })
    }
    pub fn coach_of(&self, club: usize) -> Option<&Coach> {
        self.coaches.iter().find(|c| c.club == Some(club))
    }
    fn coach_at(&mut self, club: usize) -> Option<&mut Coach> {
        self.coaches.iter_mut().find(|c| c.club == Some(club))
    }
    pub fn rivals(&self) -> impl Iterator<Item = &Coach> {
        self.coaches.iter().filter(|c| c.rival)
    }
    /// Neighbours meet in front of bigger crowds.
    pub fn derby(&self, [a, b]: [usize; 2]) -> bool {
        self.regions[a] == self.regions[b]
    }
    /// Give every club a coach and the manager a handful of personal rivals.
    pub(crate) fn hire_everyone(&mut self) {
        let mut serial = 0;
        for id in 0..self.teams.len() + 12 {
            let club = (id < self.teams.len()).then_some(id);
            let nation = club.map_or(0, |id| self.teams[id].nation);
            let fame = match club {
                Some(id) => self.teams[id].standing() + self.rng.normal() * 4.,
                None => 8. + self.rng.unit() * 70.,
            };
            serial += 1;
            let mut c = Coach::create(&mut self.rng, nation, fame.clamp(2., 98.), serial);
            c.club = club.filter(|&id| id != self.manager);
            self.coaches.push(c);
        }
        // Two rivals close by, others one and two levels higher.
        let league = self.league();
        let german = league < crate::world::TIERS;
        let places = if german {
            [
                league,
                league,
                (league + 1).min(crate::world::TIERS - 1),
                (league + 2).min(crate::world::TIERS - 1),
            ]
        } else {
            [league; 4]
        };
        let mut styles = [
            Style::Presser,
            Style::Wall,
            Style::Attacker,
            Style::Tinkerer,
        ];
        self.rng.shuffle(&mut styles);
        for (division, style) in places.into_iter().zip(styles) {
            let clubs: Vec<usize> = self.divisions[division]
                .iter()
                .copied()
                .filter(|&id| self.coach_of(id).is_some_and(|c| !c.rival) && id != self.manager)
                .collect();
            let club = clubs[self.rng.pick(clubs.len())];
            let age = 37 + self.rng.pick(9) as u8;
            let wits = 0.6 + 0.3 * self.rng.unit();
            let c = self.coach_at(club).expect("the club has a coach");
            (c.rival, c.style, c.age, c.wits, c.heat) = (true, style, age, wits, 20.);
        }
        self.shape_teams();
    }
    fn shape_teams(&mut self) {
        for c in &self.coaches {
            if let Some(club) = c.club {
                let t = &mut self.teams[club];
                t.shape = c.shape;
                [t.plan, t.press] = c.style.usual();
            }
        }
    }
    /// The plan a coach starts a match with.
    pub(crate) fn mind(&self, club: usize, other: usize, home: bool) -> Option<Mind> {
        if club == self.manager {
            return None;
        }
        let c = self.coach_of(club)?;
        let t = &self.teams[club];
        let mut start = Tactics::from(t);
        let gap = t.level - self.teams[other].level + if home { 0.8 } else { -0.8 };
        if gap < -3.5 && c.style != Style::Attacker {
            start.plan = start.plan.saturating_sub(1);
        } else if gap > 3.5 && c.style != Style::Wall {
            start.plan = (start.plan + 1).min(2);
        }
        let mut wits = c.wits;
        if other == self.manager {
            // Old scores sharpen the preparation.
            wits = (wits + c.heat * 0.0015).min(1.);
            // A coin that always falls the same way for one fixture.
            let coin =
                Rng(u64::from(c.id) * 7877 + (self.year * 1000 + self.slot_id()) as u64).unit();
            let usual = self
                .habits
                .iter()
                .max_by(|a, b| a.1.total_cmp(&b.1))
                .map(|h| h.0);
            if let Some(usual) = usual {
                let known = familiarity(&self.habits, usual);
                let bonus = if c.style == Style::Tinkerer { 0.3 } else { 0. };
                if coin < (wits * 0.7 + bonus) * known {
                    start = reply(usual, start, false);
                }
            }
        }
        Some(Mind {
            style: c.style,
            wits,
            start,
        })
    }
    /// After a match the league has seen how the manager's team plays.
    pub(crate) fn note_habits(&mut self) {
        let m = &self.live;
        let side = self.side();
        let mut shares: Habits = vec![];
        let total: u32 = m.spells.iter().map(|s| s.duration).sum();
        for s in &m.spells {
            let t = Tactics {
                shape: s.tactics.shape,
                plan: s.tactics.plan,
                press: s.tactics.press,
            };
            let share = s.duration as f32 / total.max(1) as f32;
            match shares.iter_mut().find(|h| h.0 == t) {
                Some(h) => h.1 += share,
                None => shares.push((t, share)),
            }
        }
        if shares.is_empty() {
            shares.push((m.tactics[side], 1.));
        }
        // The latest match counts for a seventh of what opponents know.
        for h in &mut self.habits {
            h.1 *= 0.86;
        }
        for (t, share) in shares {
            match self.habits.iter_mut().find(|h| h.0 == t) {
                Some(h) => h.1 += share * 0.14,
                None => self.habits.push((t, share * 0.14)),
            }
        }
        self.habits.retain(|h| h.1 > 0.01);
    }
    /// Remember a meeting with the manager and what it meant.
    pub(crate) fn note_duel(&mut self) {
        let ids = self.live.ids;
        let s = self.side();
        let score = [self.live.score[s], self.live.score[1 - s]];
        let derby = self.derby(ids);
        let (year, club) = (self.year, self.manager);
        let gap = score[0] - score[1];
        if let Some(c) = self.coach_at(ids[1 - s]) {
            c.duels[(1 - gap.signum()) as usize] += 1;
            c.last = Some(Duel { year, score, club });
            let close = if gap.abs() <= 1 { 3. } else { 1. };
            let grudge = if gap > 2 { 5. } else { 0. };
            c.heat = (c.heat + 3. + close + grudge + if derby { 4. } else { 0. }).min(100.);
        }
        if derby {
            let harsh = self.start.level.impatience();
            let b = &mut self.board;
            b.trust =
                (b.trust + [-2.5 * harsh, 0., 3.][(gap.signum() + 1) as usize]).clamp(0., 100.);
            for p in &mut self.teams[club].players {
                p.morale = (p.morale + 3. * gap.signum() as f32).clamp(5., 100.);
            }
            if gap != 0 {
                self.tell(News::Derby {
                    club: ids[1 - s],
                    won: gap > 0,
                });
            }
        }
    }
    /// Clubs look for somebody new after a bad season, and the rivals stay close.
    pub(crate) fn coach_summer(&mut self, tables: &[Vec<usize>]) {
        for table in tables {
            let n = table.len() as f32;
            for (place, &id) in table.iter().enumerate() {
                let usual = self.teams[id].standing() + 14. * (0.5 - place as f32 / (n - 1.)) * 1.4;
                let chance = if place + 2 >= table.len() {
                    0.5
                } else if place as f32 > n * 0.6 {
                    0.18
                } else {
                    0.04
                };
                let luck = self.rng.unit();
                if let Some(c) = self.coach_at(id) {
                    c.fame += (usual - c.fame) * 0.3;
                    if luck < chance {
                        c.club = None;
                    }
                }
            }
        }
        for c in &mut self.coaches {
            c.age += 1;
            c.heat *= 0.9;
        }
        // Old coaches stop. A retired rival leaves his place to somebody the manager knows well.
        let limit = |c: &Coach| c.age >= if c.rival { 66 } else { 63 };
        let gone: Vec<Coach> = self.coaches.iter().filter(|c| limit(c)).cloned().collect();
        self.coaches.retain(|c| !limit(c));
        for c in gone.iter().filter(|c| c.rival) {
            self.tell(News::RivalRetired {
                name: c.name.clone(),
            });
            let next = self
                .coaches
                .iter_mut()
                .filter(|c| !c.rival && c.age < 56)
                .max_by(|a, b| a.heat.total_cmp(&b.heat));
            if let Some(next) = next {
                next.rival = true;
                next.wits = next.wits.max(0.6);
            }
        }
        self.follow();
        self.fill_benches();
    }
    /// At least two rivals work in the manager's division.
    fn follow(&mut self) {
        let clubs = self.divisions[self.league()].clone();
        let here = |c: &Coach| c.club.is_some_and(|id| clubs.contains(&id));
        loop {
            if self.rivals().filter(|c| here(c)).count() >= 2 {
                break;
            }
            let next = self
                .rivals()
                .filter(|c| !here(c))
                .max_by(|a, b| a.heat.total_cmp(&b.heat))
                .map(|c| c.id);
            let free: Vec<usize> = clubs
                .iter()
                .copied()
                .filter(|&id| id != self.manager && self.coach_of(id).is_none_or(|c| !c.rival))
                .collect();
            let Some(id) = next.filter(|_| !free.is_empty()) else {
                break;
            };
            let club = free[self.rng.pick(free.len())];
            self.appoint(id, club);
        }
    }
    /// A coach takes over a club and brings his ideas.
    fn appoint(&mut self, id: u32, club: usize) {
        if let Some(old) = self.coach_at(club) {
            old.club = None;
        }
        let Some(c) = self.coaches.iter_mut().find(|c| c.id == id) else {
            return;
        };
        c.club = Some(club);
        let (name, rival) = (c.name.clone(), c.rival);
        let t = &mut self.teams[club];
        t.shape = c.shape;
        [t.plan, t.press] = c.style.usual();
        if rival {
            self.tell(News::RivalMoves { name, club });
        } else if self.divisions[self.league()].contains(&club) {
            self.tell(News::NewCoach { name, club });
        }
    }
    /// Every club without a coach signs the most suitable one who is free.
    pub(crate) fn fill_benches(&mut self) {
        for club in 0..self.teams.len() {
            if club == self.manager || self.coach_of(club).is_some() {
                continue;
            }
            let standing = self.teams[club].standing();
            let nation = self.teams[club].nation;
            let fits = self
                .coaches
                .iter()
                .filter(|c| c.club.is_none() && (c.fame - standing).abs() < 16.)
                .filter(|c| c.nation == nation || self.teams[club].tier == 5)
                .min_by(|a, b| {
                    (a.fame - standing)
                        .abs()
                        .total_cmp(&(b.fame - standing).abs())
                })
                .map(|c| c.id);
            let id = fits.unwrap_or_else(|| {
                let id = self.coaches.iter().map(|c| c.id).max().unwrap_or(0) + 1;
                let fame = (standing + self.rng.normal() * 4.).clamp(2., 98.);
                let c = Coach::create(&mut self.rng, nation, fame, id);
                self.coaches.push(c);
                id
            });
            self.appoint(id, club);
        }
        // Forgotten coaches find other work.
        let mut idle: Vec<(f32, u32)> = self
            .coaches
            .iter()
            .filter(|c| c.club.is_none() && !c.rival)
            .map(|c| (c.heat, c.id))
            .collect();
        if idle.len() > 30 {
            idle.sort_by(|a, b| a.0.total_cmp(&b.0));
            let drop: Vec<u32> = idle[..idle.len() - 30].iter().map(|i| i.1).collect();
            self.coaches.retain(|c| !drop.contains(&c.id));
        }
    }
    /// The managed club changes: one coach loses a job, another one gets it.
    pub(crate) fn swap_dugouts(&mut self, new: usize) {
        if let Some(c) = self.coach_at(new) {
            c.club = None;
            c.heat = (c.heat + 15.).min(100.);
        }
    }
    /// A rival with a stronger club looks at the manager's best players.
    pub(crate) fn rival_bid(&mut self) -> Option<(u32, usize)> {
        let level = self.club().level;
        let clubs: Vec<usize> = self
            .rivals()
            .filter_map(|c| c.club)
            .filter(|&id| self.teams[id].level > level - 1.5)
            .collect();
        if clubs.is_empty() || self.rng.unit() > 0.22 {
            return None;
        }
        let club = clubs[self.rng.pick(clubs.len())];
        let target = self.teams[club].level;
        let p = self
            .club()
            .players
            .iter()
            .filter(|p| p.age < 31 && (p.overall() - target).abs() < 5. && !p.leaving)
            .max_by(|a, b| a.overall().total_cmp(&b.overall()))?;
        Some((p.id, club))
    }
    pub(crate) fn note_poaching(&mut self, club: usize) {
        if let Some(c) = self.coach_at(club).filter(|c| c.rival) {
            c.taken += 1;
            c.heat = (c.heat + 12.).min(100.);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::longrun::autopilot;

    #[test]
    fn every_setting_has_a_counter() {
        for shape in 0..3 {
            for plan in 0..3 {
                for press in 0..3 {
                    let t = Tactics { shape, plan, press };
                    assert_eq!(t.edge(t), 0);
                    let best = reply(t, t, true);
                    assert_eq!(best.edge(t), 3);
                    assert_eq!(t.edge(best), -3);
                }
            }
        }
    }
    #[test]
    fn opponents_learn_a_plan_and_forget_it_again() {
        let mut g = Game::new();
        let one = Tactics::from(g.club());
        let other = Tactics {
            shape: 2,
            plan: 2,
            press: 2,
        };
        assert_eq!(familiarity(&g.habits, one), 0.);
        let mut last = 0.;
        for _ in 0..10 {
            autopilot(&mut g);
            let now = familiarity(&g.habits, one);
            assert!(now >= last);
            last = now;
        }
        assert!(last > 0.5, "{last}");
        assert!(familiarity(&g.habits, other) < 0.05);
        assert!(g.live.read[g.side()] > 0.2);
        // A new plan surprises everybody, also in the middle of a match.
        let side = g.side();
        g.live.until(1000, &g.teams, Some(0));
        let t = &mut g.teams[0];
        (t.shape, t.plan, t.press) = (other.shape, other.plan, other.press);
        g.live.until(1001, &g.teams, Some(0));
        assert_eq!(g.live.read[side], 0.);
    }
    #[test]
    fn coaches_change_their_plan_during_a_match() {
        let mut g = Game::new();
        let (mut switched, mut chased) = (0, 0);
        for seed in 0..40 {
            g.live = g.fixture(g.live.ids);
            g.live.rng = Rng(seed * 991 + 5);
            let other = 1 - g.side();
            g.live.until(4000, &g.teams, Some(0));
            // Force a late deficit for the opponent.
            g.live.score = [0; 2];
            g.live.score[1 - other] = 1;
            g.live.until(4500, &g.teams, Some(0));
            chased += usize::from(g.live.tactics[other].plan == 2);
            switched += usize::from(
                g.live
                    .log
                    .iter()
                    .any(|e| e.side == other && matches!(e.note, crate::pitch::Note::Switch(_))),
            );
            assert!(
                g.live
                    .log
                    .iter()
                    .all(|e| e.side == other || !matches!(e.note, crate::pitch::Note::Switch(_)))
            );
        }
        assert!(switched >= 30 && chased >= 20, "{switched} {chased}");
    }
    #[test]
    fn rivals_stay_close_over_a_whole_career() {
        let mut g = Game::new();
        assert_eq!(g.rivals().count(), 4);
        for _ in 0..3 {
            let year = g.year;
            while g.year == year {
                autopilot(&mut g);
            }
            let here = g.divisions[g.league()].clone();
            let near = g
                .rivals()
                .filter(|c| c.club.is_some_and(|id| here.contains(&id)))
                .count();
            assert!(near >= 2, "{near}");
            for id in 0..g.teams.len() {
                let n = g.coaches.iter().filter(|c| c.club == Some(id)).count();
                assert_eq!(n, usize::from(id != g.manager), "{id}");
            }
        }
        assert!(g.rivals().any(|c| c.last.is_some() && c.heat > 20.));
        let sold = g.club().players[3].id;
        let rival = g.rivals().find_map(|c| c.club).unwrap();
        let before = g.coach_of(rival).unwrap().heat;
        g.sell(sold, rival, 100);
        assert!(g.coach_of(rival).unwrap().heat > before);
    }
    /// Points per match when the manager never changes the plan and when he does.
    #[test]
    #[ignore = "many seasons to compare fixed and varied plans"]
    fn variety_pays() {
        let season = |seed: u32, way: usize| {
            let mut g = Game::create(crate::world::Start {
                seed,
                club: 0,
                level: Default::default(),
                challenge: Default::default(),
            });
            let mut halves = [[0.; 2]; 2];
            let year = g.year;
            let mut n = 0;
            while g.year == year && g.dismissed.is_none() {
                g.delegate_cards();
                let (shape, plan, press) = match way {
                    0 => (0, 1, 1),
                    1 => (1, 2, 2),
                    2 => [(0, 1, 1), (1, 2, 2), (2, 0, 0)][n % 3],
                    _ => {
                        let t = g
                            .scouted()
                            .map_or(Tactics::from(g.club()), |t| reply(t, t, true));
                        (t.shape, t.plan, t.press)
                    }
                };
                let t = &mut g.teams[0];
                (t.shape, t.plan, t.press) = (shape, plan, press);
                g.refresh_live();
                let id = g.manager;
                g.live.until(5400, &g.teams, Some(id));
                let s = g.side();
                let gap = g.live.score[s] - g.live.score[1 - s];
                let half = &mut halves[usize::from(n >= 11)];
                half[0] += [0., 1., 3.][(gap.signum() + 1) as usize];
                half[1] += 1.;
                n += 1;
                g.settle();
                g.next();
            }
            halves
        };
        let seeds: Vec<u32> = (1..=24).collect();
        let mut means = vec![];
        for (way, name) in ["balanced", "all-out", "varied", "counter"]
            .iter()
            .enumerate()
        {
            let list: Vec<_> = std::thread::scope(|scope| {
                let jobs: Vec<_> = seeds
                    .iter()
                    .map(|&seed| {
                        let season = &season;
                        scope.spawn(move || season(seed, way))
                    })
                    .collect();
                jobs.into_iter().map(|j| j.join().unwrap()).collect()
            });
            let of = |h: usize| {
                list.iter().map(|l| l[h][0]).sum::<f32>()
                    / list.iter().map(|l| l[h][1]).sum::<f32>()
            };
            println!(
                "all {name}: first half {:.2}, second half {:.2}",
                of(0),
                of(1)
            );
            means.push([of(0), of(1)]);
        }
        assert!(means[2][1] > means[0][1]);
    }
    /// Points per match of every setting against every other one between equal teams.
    #[test]
    #[ignore = "measures the balance of the tactics"]
    fn tactics_table() {
        let g = Game::new();
        let games: u64 = std::env::var("GAMES").map_or(300, |v| v.parse().unwrap());
        let tier: usize = std::env::var("TIER").map_or(2, |v| v.parse().unwrap());
        let ids = &g.divisions[tier];
        let all: Vec<Tactics> = (0..27)
            .map(|i| Tactics {
                shape: i / 9,
                plan: i / 3 % 3,
                press: i % 3,
            })
            .collect();
        let play = |x: Tactics, y: Tactics, n: u64| {
            let mut points = [0.; 2];
            let mut goals = [0.; 2];
            for seed in 0..n {
                let mut t = g.teams[ids[seed as usize % ids.len()]].clone();
                t.price = 5;
                let mut pair = vec![t.clone(), t];
                for (t, k) in pair.iter_mut().zip([x, y]) {
                    (t.shape, t.plan, t.press) = (k.shape, k.plan, k.press);
                }
                let turned = seed % 2 == 1;
                let mut m = Match::new(
                    if turned { [1, 0] } else { [0, 1] },
                    &pair,
                    seed * 7919 + 3,
                    tier > 0,
                );
                m.until(5400, &pair, None);
                let s = usize::from(turned);
                let (a, b) = (m.score[s], m.score[1 - s]);
                points[0] += match a.cmp(&b) {
                    std::cmp::Ordering::Greater => 3.,
                    std::cmp::Ordering::Equal => 1.,
                    _ => 0.,
                };
                goals[0] += a as f32;
                goals[1] += b as f32;
            }
            [
                points[0] / n as f32,
                goals[0] / n as f32,
                goals[1] / n as f32,
            ]
        };
        let run = |rows: Vec<(Tactics, Tactics)>| -> Vec<[f32; 3]> {
            let size = rows.len().div_ceil(12);
            std::thread::scope(|scope| {
                let jobs: Vec<_> = rows
                    .chunks(size)
                    .map(|part| {
                        let play = &play;
                        scope.spawn(move || {
                            part.iter()
                                .map(|&(x, y)| play(x, y, games))
                                .collect::<Vec<_>>()
                        })
                    })
                    .collect();
                jobs.into_iter().flat_map(|j| j.join().unwrap()).collect()
            })
        };
        println!("plan/press of the row against plan/press of the column, both 4-4-2");
        let nine = &all[..9];
        let rows = nine
            .iter()
            .flat_map(|&x| nine.iter().map(move |&y| (x, y)))
            .collect();
        let list = run(rows);
        for (i, row) in list.chunks(9).enumerate() {
            let mean = row.iter().map(|r| r[0]).sum::<f32>() / 9.;
            println!(
                "{}{} {} | mean {mean:.2} | for {:.2} against {:.2}",
                nine[i].plan,
                nine[i].press,
                row.iter()
                    .map(|r| format!("{:.2}", r[0]))
                    .collect::<Vec<_>>()
                    .join(" "),
                row.iter().map(|r| r[1]).sum::<f32>() / 9.,
                row.iter().map(|r| r[2]).sum::<f32>() / 9.
            );
        }
        println!("formation of the row against the column, balanced");
        let shapes: Vec<Tactics> = (0..3)
            .map(|shape| Tactics {
                shape,
                plan: 1,
                press: 1,
            })
            .collect();
        let list = run(shapes
            .iter()
            .flat_map(|&x| shapes.iter().map(move |&y| (x, y)))
            .collect());
        for row in list.chunks(3) {
            println!(
                "{}",
                row.iter()
                    .map(|r| format!("{:.2}", r[0]))
                    .collect::<Vec<_>>()
                    .join(" ")
            );
        }
    }
}
