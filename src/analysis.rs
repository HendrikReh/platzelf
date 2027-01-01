//! Team observations for one uninterrupted spell of tactical instructions.
use crate::{model::Team, pitch::Point};
use serde::{Deserialize, Serialize};

pub const CELLS: usize = 150;
pub type Grid = [f32; CELLS];

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Instructions {
    pub shape: usize,
    pub plan: usize,
    pub press: usize,
    pub runs: [Option<Point>; 11],
}
impl From<&Team> for Instructions {
    fn from(t: &Team) -> Self {
        Self {
            shape: t.shape,
            plan: t.plan,
            press: t.press,
            runs: t.runs,
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Spell {
    pub tactics: Instructions,
    pub start: u32,
    pub duration: u32,
    pub possession: u32,
    pub xg: [f32; 2],
    pub positions: Vec<u16>,
}
impl Spell {
    pub fn begin(spells: &mut Vec<Spell>, team: &Team, time: u32, has_ball: bool) {
        let tactics = Instructions::from(team);
        if spells.last().is_none_or(|s| s.tactics != tactics) {
            spells.push(Self {
                tactics,
                start: time,
                duration: 0,
                possession: 0,
                xg: [0.; 2],
                positions: vec![0; CELLS],
            });
        }
        let current = spells.last_mut().unwrap();
        current.duration += 1;
        current.possession += u32::from(has_ball);
    }
    // Normalise by player-seconds so longer spells and dismissals don't increase intensity.
    pub fn distribution(&self) -> Grid {
        let total = self
            .positions
            .iter()
            .map(|&v| u32::from(v))
            .sum::<u32>()
            .max(1) as f32;
        std::array::from_fn(|i| self.positions[i] as f32 / total)
    }
    pub fn final_third(&self, side: usize) -> f32 {
        self.distribution()
            .iter()
            .enumerate()
            .filter(|(cell, _)| {
                let column = cell % 15;
                if side == 0 { column >= 10 } else { column < 5 }
            })
            .map(|(_, value)| value)
            .sum()
    }
    pub fn change_from(&self, previous: &Self) -> Grid {
        let before = previous.distribution();
        let after = self.distribution();
        std::array::from_fn(|i| after[i] - before[i])
    }
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Kind {
    Sprint,
    Loss,
    Receive,
    Press,
    Chance,
    Exit,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Action {
    pub kind: Kind,
    pub side: usize,
    pub player: usize,
    pub time: u32,
    pub cell: usize,
    pub own: bool,
    pub score_state: i32,
}
impl Action {
    pub fn new(kind: Kind, side: usize, player: usize, m: &crate::pitch::Match, at: Point) -> Self {
        Self {
            kind,
            side,
            player,
            time: m.time,
            cell: (at[0] / 7.) as usize + 15 * (at[1] / 6.8) as usize,
            own: side == m.owner,
            score_state: (m.score[side] - m.score[1 - side]).signum(),
        }
    }
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Performance {
    pub id: u32,
    pub seconds: u32,
    pub sprints: u16,
    pub load: f32,
    pub received: u16,
    pub lost: u16,
    pub exits: u16,
    pub pressed: u16,
    pub shots: u16,
    pub skill: f32,
    pub readiness: f32,
}

/// Sample only the managed club, once before each completed training block.
/// Players are identified by number, because squads change.
#[derive(Clone, Serialize, Deserialize)]
pub struct Progress {
    pub year: usize,
    pub game: usize,
    pub players: Vec<(u32, [f32; 12])>,
}
impl Progress {
    pub fn sample(p: &crate::model::Player) -> [f32; 12] {
        let a = &p.profile;
        [
            p.overall(),
            a.touch,
            a.passing,
            a.finishing,
            a.tackling,
            a.left_foot.min(a.right_foot),
            a.sprint,
            a.endurance,
            a.strength,
            a.decision,
            a.positioning,
            a.save(),
        ]
    }
}
