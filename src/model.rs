use crate::pitch::Match;
use crate::training::{Report, Week};
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;

pub const CLUBS: [&str; 24] = [
    "SV Eichenau",
    "TSV Moorfeld",
    "FC Hainburg",
    "VfL Nordtal",
    "SV Heidetal",
    "TuS Waldrode",
    "SC Birkheim",
    "FC Auetal",
    "VfB Kiesdorf",
    "SV Leinefurt",
    "TSG Osterhof",
    "FSV Rotheide",
    "SV Steinau",
    "FC Blauwerder",
    "TuS Elben",
    "TSV Hohenrain",
    "VfL Erlen",
    "FC Wiesenau",
    "SV Altenhorst",
    "SC Nordheide",
    "SG Windtal",
    "VfB Seebruch",
    "TSV Westried",
    "SC Falkenrode",
];
pub const LEAGUES: [&str; 2] = ["Kreisliga Heide", "Bezirksliga Heide"];
pub const SHAPES: [&str; 3] = ["4-4-2", "4-3-3", "3-5-2"];
pub const ROLES: [[&str; 11]; 3] = [
    [
        "TW", "LV", "IV", "IV", "RV", "LM", "ZM", "ZM", "RM", "ST", "ST",
    ],
    [
        "TW", "LV", "IV", "IV", "RV", "ZM", "ZM", "ZM", "LA", "ST", "RA",
    ],
    [
        "TW", "IV", "IV", "IV", "LM", "ZM", "ZM", "ZM", "RM", "ST", "ST",
    ],
];
pub const PLAN: [&str; 3] = ["Defensiv", "Balance", "Offensiv"];

const FIRST: [&str; 24] = [
    "Finn", "Lukas", "Jonas", "Noah", "Emil", "Felix", "Sven", "Kai", "Malik", "Jan", "David",
    "Leo", "Elias", "Till", "Mats", "Ali", "Tim", "Ole", "Max", "Ben", "Niklas", "Timo", "Amir",
    "Juri",
];
const LAST: [&str; 48] = [
    "Busch", "Voss", "Bauer", "Yilmaz", "Herzog", "Klein", "Seidel", "Beck", "Koch", "Kramer",
    "Wolf", "Haas", "Kruse", "Roth", "Engel", "Krüger", "Peters", "Hahn", "Kaya", "Frank",
    "Friese", "Bode", "Schulz", "Berg", "Kroll", "Wiese", "Lenz", "Fink", "Brandt", "Meyer",
    "Wagner", "Richter", "Stahl", "Schmidt", "Hesse", "Winter", "Kraus", "Otto", "Scholz", "Grote",
    "Kurz", "Sander", "Müller", "Hoff", "Dorn", "Lang", "Jung", "Decker",
];

#[derive(Clone, Serialize, Deserialize)]
pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 32) as u32
    }
    pub fn unit(&mut self) -> f32 {
        self.next() as f32 / u32::MAX as f32
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Player {
    #[serde(default)]
    pub dev: crate::training::Development,
    #[serde(default)]
    pub profile: crate::profile::Profile,
    pub first: String,
    pub name: String,
    pub role: String,
    pub left: bool,
    pub skill: f32,
    pub fitness: f32,
    pub goals: u16,
    #[serde(default)]
    pub euro_goals: u16,
    pub games: u16,
    pub yellow: u16,
    pub red: u16,
    pub ban: u8,
    #[serde(default)]
    pub other_ban: u8,
    #[serde(default)]
    pub other_yellow: u16,
    #[serde(default)]
    pub other_red: u16,
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Team {
    #[serde(default)]
    pub pro: bool,
    #[serde(default)]
    pub blocks: usize,
    #[serde(default)]
    pub plan_settings: crate::training::Plan,
    pub runs: [Option<[f32; 2]>; 11],
    pub practice: u8,
    pub delegate: bool,
    pub debt: u8,
    pub players: Vec<Player>,
    pub shape: usize,
    pub plan: usize,
    pub press: usize,
    pub points: i32,
    pub gf: i32,
    pub ga: i32,
    pub wins: i32,
    pub draws: i32,
    pub losses: i32,
    pub money: i32,
    pub training: Week,
    pub lights: bool,
    pub coach: bool,
    pub price: i32,
}
impl Team {
    pub fn lineup(&self) -> [usize; 11] {
        let mut line = [99; 11];
        for i in 0..11 {
            let candidates =
                (0..self.players.len()).filter(|p| self.players[*p].ban == 0 && !line.contains(p));
            line[i] = candidates
                .max_by_key(|&p| {
                    ((self.players[p].rating(self.shape, i)
                        - if self.pro {
                            (92. - self.players[p].fitness).max(0.) * 0.78
                        } else {
                            0.
                        })
                        * 100.) as i32
                })
                .unwrap_or(99);
        }
        line
    }
    pub fn new(id: usize, r: &mut Rng, pro: bool) -> Self {
        let mut players = vec![];
        for i in 0..if pro { 25 } else { 18 } {
            let role = if i < 11 {
                ROLES[0][i]
            } else {
                [
                    "TW", "IV", "LV", "RV", "ZM", "ST", "RM", "TW", "IV", "ZM", "ZM", "LM", "RM",
                    "ST",
                ][i - 11]
            };
            let mut player = Player {
                first: FIRST[(id * 7 + i * 5 + id / 2) % 24].into(),
                name: LAST[(i * 7 + id * 13) % 48].into(),
                role: role.into(),
                left: role.starts_with('L') || (!role.starts_with('R') && r.unit() < 0.3),
                skill: if pro {
                    73. + r.unit() * 16. - (id % 18) as f32 * 0.35
                } else {
                    49. + (id / 12) as f32 * 9. + r.unit() * 19.
                },
                fitness: 89. + 11. * r.unit(),
                ..Default::default()
            };
            player.init_profile(id, i);
            players.push(player);
        }
        Team {
            players,
            pro,
            lights: pro,
            coach: pro,
            delegate: pro,
            money: if pro { 12500000 } else { 12500 },
            shape: if id == 0 { 0 } else { id % 3 },
            plan: 1,
            press: 1,
            price: if pro { 32 } else { 6 },

            ..Default::default()
        }
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct ResultLine {
    pub ids: [usize; 2],
    pub score: [i32; 2],
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Game {
    #[serde(default)]
    pub progress: Vec<crate::analysis::Progress>,
    pub teams: Vec<Team>,
    pub divisions: Vec<Vec<usize>>,
    #[serde(default)]
    pub europe: Option<crate::europe::Europe>,
    pub year: usize,
    pub day: usize,
    pub history: Vec<Vec<ResultLine>>,
    pub live: Match,
    pub manager: usize,
    pub report: String,
    #[serde(default)]
    pub reports: Vec<Report>,
    #[serde(default)]
    pub planned: Option<Week>,
    #[serde(default)]
    pub training_due: bool,
    pub alpha: u8,
    pub speed: usize,
}
impl Game {
    pub fn init_profiles(&mut self) {
        self.live.european = self.continental();
        for (club, t) in self.teams.iter_mut().enumerate() {
            for (p, player) in t.players.iter_mut().enumerate() {
                player.init_profile(club, p);
            }
        }
    }
    pub fn new() -> Self {
        let mut r = Rng(36823);
        let teams: Vec<_> = (0..24).map(|i| Team::new(i, &mut r, false)).collect();
        let divisions = vec![(0..12).collect(), (12..24).collect()];
        let live = Match::new([0, 11], &teams, 20260000, false);
        Self {
            progress: vec![],
            teams,
            divisions,
            europe: None,
            year: 2026,
            day: 0,
            history: vec![],
            live,
            manager: 0,
            report: String::new(),
            reports: Vec::new(),
            planned: None,
            training_due: false,
            alpha: 15,
            speed: 3,
        }
    }
    pub fn side(&self) -> usize {
        usize::from(self.live.ids[1] == self.manager)
    }
    pub fn league(&self) -> usize {
        self.divisions
            .iter()
            .position(|v| v.contains(&self.manager))
            .unwrap()
    }
    pub fn table(&self, l: usize) -> Vec<usize> {
        let mut ids = self.divisions[l].clone();
        ids.sort_by_key(|&i| {
            let t = &self.teams[i];
            Reverse((t.points, t.gf - t.ga, t.gf))
        });
        ids
    }
    pub fn fixtures(&self, d: usize) -> Vec<[usize; 2]> {
        let mut pairs = vec![];
        for div in &self.divisions {
            let mut ids = div.clone();
            let n = ids.len();
            let leg = n - 1;
            ids[1..].rotate_right(d % leg);
            for k in 0..n / 2 {
                let mut pair = [ids[k], ids[leg - k]];
                if (if k == 0 { d % leg % 2 == 1 } else { k % 2 == 1 }) ^ (d >= leg) {
                    pair.reverse()
                }
                pairs.push(pair);
            }
        }
        pairs
    }
    pub fn fixture(&self, ids: [usize; 2]) -> Match {
        let mut m = Match::new(
            ids,
            &self.teams,
            (self.year * 100000 + self.round_id() * 128 + ids[0]) as u64,
            self.europe.is_some() || self.divisions[1].contains(&ids[0]),
        );
        m.european = self.continental();
        m
    }
    fn record(&mut self, m: &Match) {
        for side in 0..2 {
            let days = self.gap(m.ids[side]);
            let euro = self.continental();
            let t = &mut self.teams[m.ids[side]];
            let a = m.score[side];
            let b = m.score[1 - side];
            if !euro {
                t.gf += a;
                t.ga += b;
                if a > b {
                    t.points += 3;
                    t.wins += 1
                } else if a == b {
                    t.points += 1;
                    t.draws += 1
                } else {
                    t.losses += 1
                }
            }
            let income = if side == 0 { m.crowd * m.ticket } else { 0 };
            t.money = t.money.saturating_add(if t.pro {
                income - 500000 + if euro { 350000 } else { 0 }
            } else {
                income + 280 - 420 - 80 * t.lights as i32 - 160 * t.coach as i32
            });
            if t.debt > 0 {
                t.debt -= 1;
                t.money -= 250;
            }
            if m.ids[side] != self.manager {
                let plan = if days <= 4 {
                    Week([
                        crate::training::Drill::Recovery,
                        crate::training::Drill::Technique,
                    ])
                } else {
                    Week([
                        crate::training::DRILLS[1 + t.blocks % 5],
                        crate::training::Drill::Passing,
                    ])
                };
                t.train(plan, &m.stats[side], days, euro && side == 1);
            }
            for (i, p) in t.players.iter_mut().enumerate() {
                let s = &m.stats[side][i];
                p.ban = p.ban.saturating_sub(1);
                p.games += u16::from(s.seconds > 0);
                p.goals += s.goals;
                if euro {
                    p.euro_goals += s.goals;
                }
                p.yellow += s.yellow;
                if s.sent {
                    p.red += 1;
                    p.ban = if s.yellow == 2 { 1 } else { 2 }
                } else if s.yellow > 0 && p.yellow % 5 == 0 {
                    p.ban = 1
                }
            }
        }
    }
    pub fn settle(&mut self) {
        if self.live.time != 5400
            || self.training_due
            || (!self.continental() && self.history.len() > self.day)
        {
            return;
        }
        self.add_report();
        self.training_due = true;
        let pairs = if self.continental() {
            self.europe.as_ref().unwrap().pairs(self.midweek().unwrap())
        } else {
            self.fixtures(self.day)
        };
        self.simulate(pairs);
    }
    fn simulate(&mut self, pairs: Vec<[usize; 2]>) {
        let mut results = vec![];
        let mut elevens = vec![];
        for ids in pairs {
            let m = if ids == self.live.ids {
                self.live.clone()
            } else {
                let mut m = self.fixture(ids);
                m.until(5400, &self.teams, None);
                m
            };
            if self.continental() {
                elevens.push(m.line);
            }
            self.record(&m);
            results.push(ResultLine {
                ids,
                score: m.score,
            });
        }
        if self.continental() {
            self.europe
                .as_mut()
                .unwrap()
                .record(results, &self.teams, self.year, &elevens);
        } else {
            self.history.push(results);
        }
    }
    pub fn next(&mut self, job: Option<usize>) {
        if self.live.time != 5400 || self.history.len() != self.day + 1 {
            return;
        }
        if self.training_due {
            let side = self.side();
            let plan = self.week();
            let days = self.gap(self.manager);
            let travel = self.continental() && side == 1;
            use crate::analysis::Progress;
            self.progress.push(Progress {
                year: self.year,
                game: self.round_id(),
                players: self.teams[self.manager]
                    .players
                    .iter()
                    .map(Progress::sample)
                    .collect(),
            });
            if self.progress.len() > 52 {
                self.progress.remove(0);
            }
            self.teams[self.manager].train(plan, &self.live.stats[side], days, travel);
            self.training_due = false;
            self.planned = None;
        }
        if let Some(k) = self.midweek() {
            if !self.continental() {
                self.switch_competition();
                let e = self.europe.as_ref().unwrap();
                let pairs = e.pairs(k);
                if let Some(&ids) = pairs.iter().find(|pair| pair.contains(&self.manager)) {
                    self.live = self.fixture(ids);
                    return;
                }
                self.simulate(pairs);
            }
            self.switch_competition();
        }
        self.day += 1;
        if self.day == self.rounds() {
            if let Some(e) = &self.europe {
                let tables: Vec<_> = (0..6).map(|i| self.table(i)).collect();
                self.report = format!(
                    "Meister  {}     ·     Champions League  {}",
                    crate::europe::name(tables[self.league()][0]),
                    crate::europe::name(e.winners[0])
                );
                self.europe = Some(crate::europe::Europe::from_tables(&tables));
            } else {
                let lower = self.table(0);
                let upper = self.table(1);
                let mut up = lower[..2].to_vec();
                let mut down = upper[10..].to_vec();
                self.report = format!(
                    "Aufstieg  {} und {}     ·     Abstieg  {} und {}",
                    CLUBS[up[0]], CLUBS[up[1]], CLUBS[down[0]], CLUBS[down[1]]
                );
                self.divisions = vec![lower[2..].to_vec(), upper[..10].to_vec()];
                self.divisions[0].append(&mut down);
                self.divisions[1].append(&mut up);
            }
            self.day = 0;
            self.year += 1;
            self.history.clear();
            self.reports.clear();
            self.planned = None;
            if let Some(i) = job {
                if self.manager != i {
                    self.progress.clear();
                }
                self.manager = i
            }
            for t in &mut self.teams {
                t.gf = 0;
                t.ga = 0;
                t.points = 0;
                t.wins = 0;
                t.draws = 0;
                t.losses = 0;
                for p in &mut t.players {
                    p.goals = 0;
                    p.euro_goals = 0;
                    p.yellow = 0;
                    p.other_yellow = 0;
                    p.other_red = 0;
                    p.other_ban = 0;
                    p.red = 0;
                    p.games = 0;
                    p.fitness = 100.;
                    p.dev.residual = 0.;
                    p.dev.sharpness *= 0.6;
                }
            }
        }
        let ids = self
            .fixtures(self.day)
            .into_iter()
            .find(|pair| pair.contains(&self.manager))
            .unwrap();
        self.live = self.fixture(ids);
    }
}
