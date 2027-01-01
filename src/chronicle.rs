//! What a career leaves behind: records, great matches and the paths of former players.
use crate::{
    life::{Alumnus, Trait},
    model::Game,
    rivals::Coach,
    text::money,
    week::News,
    world::{DAYS, division_name},
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mark {
    Win,
    Loss,
    Streak,
    Crowd,
    Points,
    Goals,
    Haul,
    Youngest,
    Oldest,
    Signing,
    Sale,
}
use Mark::*;
pub const MARKS: [Mark; 11] = [
    Win, Loss, Streak, Crowd, Points, Goals, Haul, Youngest, Oldest, Signing, Sale,
];
impl Mark {
    pub fn name(self) -> &'static str {
        tr!([
            "record.win",
            "record.loss",
            "record.streak",
            "record.crowd",
            "record.points",
            "record.goals",
            "record.haul",
            "record.youngest",
            "record.oldest",
            "record.signing",
            "record.sale",
        ][self as usize])
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Record {
    pub mark: Mark,
    pub value: i32,
    pub year: usize,
    /// The manager's club at the time.
    pub club: usize,
    pub name: String,
    pub other: Option<usize>,
    pub score: [i32; 2],
}
impl Record {
    pub fn value(&self) -> String {
        match self.mark {
            Win | Loss => format!("{}:{}", self.score[0], self.score[1]),
            Streak => tr!("record.matches", n = self.value),
            Crowd => crate::text::whole(self.value.into()),
            Points => tr!("record.points_value", n = self.value),
            Goals | Haul => tr!("record.goals_value", n = self.value),
            Youngest | Oldest => tr!("record.years", n = self.value),
            Signing | Sale => money(self.value.into()),
        }
    }
    /// Who or against whom.
    pub fn about(&self) -> String {
        let club = |id| crate::europe::name(id);
        match (self.mark, self.other) {
            (Win | Loss | Crowd, Some(id)) => tr!("record.against", club = club(id)),
            (Signing, Some(id)) => tr!("record.from", name = self.name, club = club(id)),
            (Sale, Some(id)) => tr!("record.to", name = self.name, club = club(id)),
            _ if self.name.is_empty() => club(self.club).into(),
            _ => self.name.clone(),
        }
    }
}
/// Why a match is remembered, the strongest reason first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Why {
    Final,
    Upset,
    Comeback,
    Derby,
    Late,
    Feast,
}
impl Why {
    pub fn text(self) -> &'static str {
        tr!([
            "great.final",
            "great.upset",
            "great.comeback",
            "great.derby",
            "great.late",
            "great.feast",
        ][self as usize])
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stage {
    League(usize),
    Cup(usize),
    Europe(usize),
}
impl Stage {
    pub fn text(self) -> String {
        match self {
            Self::League(d) => division_name(d).into(),
            Self::Cup(k) => format!(
                "{}  ·  {}",
                tr!("competition.cup"),
                crate::cup::round_name(k)
            ),
            Self::Europe(k) => format!(
                "{}  ·  {}",
                tr!("competition.europe_short"),
                crate::europe::stage(k)
            ),
        }
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Great {
    pub year: usize,
    pub day: usize,
    pub club: usize,
    pub ids: [usize; 2],
    pub score: [i32; 2],
    pub why: Why,
    pub stage: Stage,
    pub crowd: i32,
    /// Scorer of at least two goals for the manager's team.
    pub hero: Option<(String, u16)>,
    /// Won or lost on penalties after a draw.
    pub shootout: Option<bool>,
}
impl Great {
    pub fn title(&self) -> &'static str {
        match self.shootout {
            Some(true) => tr!("great.shootout_won"),
            Some(false) => tr!("great.shootout_lost"),
            None => self.why.text(),
        }
    }
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Memory {
    pub records: Vec<Record>,
    pub greats: Vec<Great>,
    /// League and cup matches without a defeat.
    pub streak: i32,
    /// Sum of the ages and number of starters this season.
    pub ages: [f32; 2],
}
impl Memory {
    pub fn record(&self, mark: Mark) -> Option<&Record> {
        self.records.iter().find(|r| r.mark == mark)
    }
    fn claim(&mut self, new: Record) {
        let old = self.records.iter_mut().find(|r| r.mark == new.mark);
        match old {
            Some(old) => {
                let better = if new.mark == Youngest {
                    new.value < old.value
                } else {
                    new.value > old.value
                };
                if better {
                    *old = new;
                }
            }
            None => self.records.push(new),
        }
    }
    /// Average age of this season's starters.
    pub fn age(&self) -> f32 {
        self.ages[0] / self.ages[1].max(1.)
    }
}
impl Game {
    fn claim(&mut self, mark: Mark, value: i32, name: String, other: Option<usize>) {
        self.claim_with(mark, value, name, other, [0; 2]);
    }
    fn claim_with(
        &mut self,
        mark: Mark,
        value: i32,
        name: String,
        other: Option<usize>,
        score: [i32; 2],
    ) {
        self.memory.claim(Record {
            mark,
            value,
            year: self.year,
            club: self.manager,
            name,
            other,
            score,
        });
    }
    fn stage_now(&self) -> Stage {
        if !self.midweek {
            Stage::League(self.league())
        } else if self.continental() {
            Stage::Europe(self.midweek_round().unwrap_or(0))
        } else {
            Stage::Cup(self.cup_round().unwrap_or(0))
        }
    }
    /// Compare the match that has just ended with everything before it.
    pub(crate) fn note_match(&mut self) {
        let s = self.side();
        let m = &self.live;
        let (ids, other, crowd) = (m.ids, m.ids[1 - s], m.crowd);
        let score = [m.score[s], m.score[1 - s]];
        let gap = score[0] - score[1];
        let t = self.club();
        let mut best: Option<(String, u16)> = None;
        for (p, stat) in t.players.iter().zip(&m.stats[s]) {
            if best.as_ref().is_none_or(|b| stat.goals > b.1) && stat.goals > 0 {
                best = Some((p.full_name(), stat.goals));
            }
        }
        let mut played: Vec<(u8, String)> = t
            .players
            .iter()
            .zip(&m.stats[s])
            .filter(|(_, stat)| stat.seconds > 0)
            .map(|(p, _)| (p.age, p.full_name()))
            .collect();
        played.sort();
        // Starters who were replaced count like those who stayed on.
        let ages: f32 = played.iter().map(|p| f32::from(p.0)).sum();
        let count = played.len() as f32;
        // The story of the score: how far behind, and when the last goal fell.
        let mut lead = 0;
        let mut worst = 0;
        let mut last = (0, 0);
        for e in &m.log {
            let now = e.score[s] - e.score[1 - s];
            if now != lead {
                last = (e.second, now - lead);
                lead = now;
                worst = worst.min(now);
            }
        }
        let stage = self.stage_now();
        let final_ = matches!(stage, Stage::Cup(6) | Stage::Europe(16));
        let gulf = self.teams[other].tier as i32 - t.tier as i32;
        let derby = self.derby(ids);
        let special = derby || self.midweek || self.day + 5 > DAYS;
        let why = if final_ {
            Some(Why::Final)
        } else if gap > 0 && gulf >= 2 {
            Some(Why::Upset)
        } else if gap > 0 && worst <= -2 {
            Some(Why::Comeback)
        } else if derby && gap >= 4 {
            Some(Why::Derby)
        } else if special && gap == 1 && last.1 > 0 && last.0 >= 87 * 60 {
            Some(Why::Late)
        } else if gap >= 7 || score[0] >= 4 && score[1] >= 4 {
            Some(Why::Feast)
        } else {
            None
        };
        if let Some(why) = why {
            let great = Great {
                year: self.year,
                day: self.day,
                club: self.manager,
                ids,
                score: m.score,
                why,
                stage,
                crowd,
                hero: best.clone().filter(|b| b.1 > 1),
                shootout: None,
            };
            // Of several similar matches in a season the clearest one is remembered.
            let size = |g: &Great| (g.score[0] - g.score[1]).abs();
            let greats = &mut self.memory.greats;
            let same = greats.iter().position(|g| {
                g.year == great.year
                    && g.why == why
                    && matches!(why, Why::Derby | Why::Late | Why::Feast)
            });
            match same {
                Some(i) if size(&greats[i]) >= size(&great) => {}
                Some(i) => {
                    greats.remove(i);
                    greats.push(great);
                }
                None => greats.push(great),
            }
        }
        self.memory.ages[0] += ages;
        self.memory.ages[1] += count;
        self.memory.streak = if gap < 0 { 0 } else { self.memory.streak + 1 };
        let streak = self.memory.streak;
        if gap > 0 {
            let value = gap * 100 + score[0];
            self.claim_with(Win, value, String::new(), Some(other), score);
        } else if gap < 0 {
            let value = -gap * 100 + score[1];
            self.claim_with(Loss, value, String::new(), Some(other), score);
        }
        if streak > 1 {
            self.claim(Streak, streak, String::new(), None);
        }
        if s == 0 {
            self.claim(Crowd, crowd, String::new(), Some(other));
        }
        if let Some((name, goals)) = best
            && goals > 1
        {
            self.claim(Haul, goals.into(), name, None);
        }
        if let (Some(young), Some(old)) = (played.first().cloned(), played.last().cloned()) {
            self.claim(Youngest, young.0.into(), young.1, None);
            self.claim(Oldest, old.0.into(), old.1, None);
        }
    }
    /// A drawn final is decided on penalties once the whole slot has been played.
    pub(crate) fn note_final(&mut self) {
        let champion = [self.cup.winner(), self.europe.winners.first().copied()];
        let (year, day, manager) = (self.year, self.day, self.manager);
        let drawn = self.memory.greats.last_mut().filter(|g| {
            g.why == Why::Final && (g.year, g.day) == (year, day) && g.score[0] == g.score[1]
        });
        if let Some(g) = drawn {
            let winner = champion[usize::from(matches!(g.stage, Stage::Europe(_)))];
            g.shootout = winner.map(|id| id == manager);
        }
    }
    pub(crate) fn note_fee(&mut self, mark: Mark, name: String, club: Option<usize>, fee: i32) {
        if fee > 0 {
            self.claim(mark, fee, name, club);
        }
    }
    /// Season totals, taken before the table is cleared.
    pub(crate) fn note_season(&mut self) {
        let points = self.club().points;
        self.claim(Points, points, String::new(), None);
        let best = self.club().players.iter().max_by_key(|p| p.goals);
        if let Some((name, goals)) = best.map(|p| (p.full_name(), p.goals))
            && goals > 0
        {
            self.claim(Goals, goals.into(), name, None);
        }
    }
    /// Former players stop, disappear from view or come back as coaches.
    pub(crate) fn alumni_summer(&mut self) {
        let mut playing: Vec<u32> = self
            .teams
            .iter()
            .flat_map(|t| &t.players)
            .chain(&self.free)
            .map(|p| p.id)
            .collect();
        playing.sort_unstable();
        let busy: Vec<u32> = self.club().helpers.iter().map(|h| h.id).collect();
        let standing = self.club().standing();
        for i in 0..self.alumni.len() {
            let a = &mut self.alumni[i];
            let Some(since) = a.retired else {
                if a.overseas.is_some_and(|end| end > self.year) {
                    continue;
                }
                if playing.binary_search(&a.id).is_err() {
                    a.retired = Some(self.year);
                }
                continue;
            };
            let years = self.year - since;
            if a.coach.is_some() || !(2..=8).contains(&years) || a.games < 80 {
                continue;
            }
            let wish = if a.traits.contains(&Trait::Leader) {
                0.2
            } else {
                0.06
            };
            if busy.contains(&a.id) || self.rng.unit() > wish {
                continue;
            }
            let id = self.coaches.iter().map(|c| c.id).max().unwrap_or(0) + 1;
            a.coach = Some(id);
            let (name, face, nation) = (a.name.clone(), a.face, a.nation);
            let fame = (standing - 4. + self.rng.normal() * 6.).clamp(4., 90.);
            let coach = Coach::pupil(&mut self.rng, nation, fame, id, name.clone(), face);
            self.coaches.push(coach);
            self.tell(News::Pupil { name });
        }
        self.memory.ages = [0.; 2];
    }
    /// What has become of a former player.
    pub fn whereabouts(&self, a: &Alumnus) -> String {
        let club = |id: usize| crate::europe::name(id);
        if let Some(h) = self.club().helpers.iter().find(|h| h.id == a.id) {
            return tr!("alumni.helper", post = h.post.name());
        }
        let coach = a
            .coach
            .and_then(|id| self.coaches.iter().find(|c| c.id == id));
        if let Some(c) = coach {
            return match c.club {
                Some(id) => tr!("alumni.coach", club = club(id)),
                None => tr!("alumni.coach_free").into(),
            };
        }
        if let Some(year) = a.retired {
            return tr!("alumni.retired", year = year);
        }
        let team = self
            .teams
            .iter()
            .position(|t| t.players.iter().any(|p| p.id == a.id));
        match team {
            Some(id) if id == self.manager => tr!("alumni.here").into(),
            Some(id) => tr!(
                "alumni.plays",
                club = club(id),
                league = division_name(self.division_of(id))
            ),
            None if a.overseas.is_some() => tr!("alumni.overseas").into(),
            None => tr!("alumni.searching").into(),
        }
    }
}
