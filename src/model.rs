use crate::pitch::Match;
use crate::training::{Report, Week};
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;

pub const SHAPES: [&str; 3] = ["4-4-2", "4-3-3", "3-5-2"];
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub enum Role {
    #[default]
    Keeper,
    LeftBack,
    CentreBack,
    RightBack,
    LeftMid,
    CentreMid,
    RightMid,
    LeftWing,
    Striker,
    RightWing,
}
use Role::*;
impl Role {
    pub fn short(self) -> &'static str {
        tr!([
            "role.keeper",
            "role.left_back",
            "role.centre_back",
            "role.right_back",
            "role.left_mid",
            "role.centre_mid",
            "role.right_mid",
            "role.left_wing",
            "role.striker",
            "role.right_wing",
        ][self as usize])
    }
    pub fn left(self) -> bool {
        matches!(self, LeftBack | LeftMid | LeftWing)
    }
    pub fn right(self) -> bool {
        matches!(self, RightBack | RightMid | RightWing)
    }
    pub fn flank(self) -> bool {
        self.left() || self.right()
    }
    /// Keeper, defence, midfield, wings and strikers.
    pub fn line(self) -> usize {
        match self {
            Keeper => 0,
            LeftBack | CentreBack | RightBack => 1,
            LeftMid | CentreMid | RightMid => 2,
            LeftWing | RightWing => 3,
            Striker => 4,
        }
    }
}
pub const ROLES: [[Role; 11]; 3] = [
    [
        Keeper, LeftBack, CentreBack, CentreBack, RightBack, LeftMid, CentreMid, CentreMid,
        RightMid, Striker, Striker,
    ],
    [
        Keeper, LeftBack, CentreBack, CentreBack, RightBack, CentreMid, CentreMid, CentreMid,
        LeftWing, Striker, RightWing,
    ],
    [
        Keeper, CentreBack, CentreBack, CentreBack, LeftMid, CentreMid, CentreMid, CentreMid,
        RightMid, Striker, Striker,
    ],
];

#[derive(Clone, Serialize, Deserialize)]
pub struct Rng(pub u64);
impl Rng {
    pub fn pick(&mut self, n: usize) -> usize {
        self.next() as usize % n.max(1)
    }
    /// Roughly normal with mean 0 and deviation 1.
    pub fn normal(&mut self) -> f32 {
        (0..6).map(|_| self.unit()).sum::<f32>() * 1.414 - 4.243
    }
    pub fn shuffle<T>(&mut self, list: &mut [T]) {
        for i in (1..list.len()).rev() {
            list.swap(i, self.pick(i + 1));
        }
    }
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
    pub id: u32,
    /// Number on the back, given by the club.
    pub shirt: u8,
    pub age: u8,
    pub nation: usize,
    /// Seed of the portrait.
    pub face: u32,
    /// Personal ceiling of the overall rating, hidden from the manager.
    pub potential: f32,
    /// How far the staff are off with their estimate, and how well they know the player.
    pub bias: f32,
    pub known: f32,
    pub traits: Vec<crate::life::Trait>,
    pub morale: f32,
    /// Recent share of possible minutes and what was promised.
    pub share: f32,
    pub promise: u8,
    pub injury: Option<crate::life::Injury>,
    pub back: bool,
    pub homegrown: bool,
    pub wage: i32,
    /// Summer in which the contract ends.
    pub until: usize,
    /// Told that the contract will not be extended.
    pub leaving: bool,
    pub seasons: Vec<crate::life::Season>,
    pub dev: crate::training::Development,
    pub profile: crate::profile::Profile,
    pub first: String,
    pub name: String,
    pub role: Role,
    pub left: bool,
    pub fitness: f32,
    pub goals: u16,
    pub euro_goals: u16,
    pub games: u16,
    pub yellow: u16,
    pub red: u16,
    pub ban: u8,
    pub other_ban: u8,
    pub other_yellow: u16,
    pub other_red: u16,
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Team {
    pub nation: usize,
    /// Level of football from 0 (Kreisliga) to 5 (first division).
    pub tier: usize,
    /// Lasting strength within the division, about -1 to 1, and the rating it attracts.
    pub wealth: f32,
    pub level: f32,
    pub rate: i32,
    pub pro: bool,
    pub blocks: usize,
    pub plan_settings: crate::training::Plan,
    pub runs: [Option<[f32; 2]>; 11],
    pub practice: u8,
    pub delegate: bool,
    pub debt: i32,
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
    pub grounds: crate::grounds::Grounds,
    /// Old favourites who work for the club.
    pub helpers: Vec<crate::stories::Helper>,
    /// Curiosity that recent events have aroused, as a share of the crowd.
    pub buzz: f32,
    pub price: i32,
}
impl Player {
    /// "K. Zimmermann" where space is short.
    pub fn short_name(&self) -> String {
        let initial = self.first.chars().next().unwrap_or(' ');
        format!("{initial}. {}", self.name)
    }
}
impl Team {
    /// Everybody wears a number of their own. Newcomers take the lowest free one.
    pub fn number_shirts(&mut self) {
        let mut used = [false; 100];
        for p in &mut self.players {
            let n = usize::from(p.shirt);
            if n == 0 || n > 99 || used[n] {
                p.shirt = 0;
            } else {
                used[n] = true;
            }
        }
        for p in &mut self.players {
            if p.shirt == 0 {
                let first = if p.role == Role::Keeper { 1 } else { 2 };
                let n = (first..100).find(|&n| !used[n]).unwrap_or(99);
                used[n] = true;
                p.shirt = n as u8;
            }
        }
    }
    pub fn lineup(&self) -> [usize; 11] {
        let mut line = [99; 11];
        for i in 0..11 {
            let candidates = (0..self.players.len())
                .filter(|p| self.players[*p].available() && !line.contains(p));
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
}
#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct ResultLine {
    pub ids: [usize; 2],
    pub score: [i32; 2],
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Game {
    pub start: crate::world::Start,
    pub rng: Rng,
    /// Last number given to a player.
    pub serial: u32,
    pub progress: Vec<crate::analysis::Progress>,
    pub teams: Vec<Team>,
    /// Six German divisions from bottom to top, then five foreign top flights.
    pub divisions: Vec<Vec<usize>>,
    pub europe: crate::europe::Europe,
    pub year: usize,
    pub day: usize,
    /// The slot between two league days.
    pub midweek: bool,
    /// Results by division and round.
    pub history: Vec<Vec<Vec<ResultLine>>>,
    pub live: Match,
    pub manager: usize,
    pub report: crate::world::Report,
    pub reports: Vec<Report>,
    pub planned: Option<Week>,
    /// Starters by player number while the squad changes.
    #[serde(skip)]
    pub chosen: Vec<u32>,
    /// Every finished season of this career.
    pub chronicle: Vec<crate::world::Chapter>,
    /// Explanations the manager has read.
    pub hints: Vec<crate::week::Hint>,
    /// The assistant varies the training plan unless the manager sets one.
    pub assist: bool,
    pub training_due: bool,
    pub alpha: u8,
    pub speed: usize,
    pub books: crate::club::Books,
    pub books_closed: crate::club::Books,
    pub ban_on_transfers: bool,
    pub free: Vec<Player>,
    pub candidates: Vec<crate::market::Candidate>,
    pub tipped: Vec<u32>,
    pub gossip: Vec<(String, usize, usize)>,
    pub alumni: Vec<crate::life::Alumnus>,
    pub window_known: bool,
    pub news: Vec<crate::week::Item>,
    pub cards: Vec<crate::week::Card>,
    pub board: crate::board::Board,
    /// Reputation of the manager from 0 to 100.
    pub fame: f32,
    pub stations: Vec<crate::board::Station>,
    /// After the sack: clubs that offer a new start.
    pub dismissed: Option<Vec<usize>>,
    pub warned_of_debt: bool,
    pub cup: crate::cup::Cup,
    /// How spoilt everybody is by recent success, from 0 to 100.
    pub glory: f32,
    pub coaches: Vec<crate::rivals::Coach>,
    /// Neighbourhood of every club. Clubs of the same one play derbies.
    pub regions: Vec<u8>,
    pub habits: crate::rivals::Habits,
    pub tales: crate::stories::Tales,
    pub memory: crate::chronicle::Memory,
    pub quest: crate::legacy::Quest,
    /// Final score of a career that is over.
    pub ended: Option<i32>,
}
impl Game {
    pub fn side(&self) -> usize {
        usize::from(self.live.ids[1] == self.manager)
    }
    pub fn table(&self, l: usize) -> Vec<usize> {
        let mut ids = self.divisions[l].clone();
        ids.sort_by_key(|&i| {
            let t = &self.teams[i];
            Reverse((t.points, t.gf - t.ga, t.gf))
        });
        ids
    }
}
