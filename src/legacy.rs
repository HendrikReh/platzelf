//! Long-term goals: voluntary challenges, the value of a career and the hall of fame.
use crate::{
    model::Game,
    world::{Chapter, Difficulty, Outcome, TIERS, division_tier},
};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Challenge {
    #[default]
    None,
    /// No signings at all, up to the Regionalliga.
    Homegrown,
    /// No transfer fees, up to the championship.
    Thrift,
    /// Champions above the Landesliga with a very young team.
    Youngsters,
    /// Twenty-five seasons with the first club.
    Faithful,
    /// From the lowest division to the European title with one club.
    Summit,
    /// League, cup and European title in one season.
    Treble,
}
use Challenge::*;
pub const CHALLENGES: [Challenge; 7] = [
    None, Homegrown, Thrift, Youngsters, Faithful, Summit, Treble,
];
/// Oldest average age of the starters that still counts as a young team.
pub const YOUNG: f32 = 23.5;
pub const LOYAL: usize = 25;
impl Challenge {
    pub fn name(self) -> &'static str {
        tr!([
            "challenge.none",
            "challenge.homegrown",
            "challenge.thrift",
            "challenge.youngsters",
            "challenge.faithful",
            "challenge.summit",
            "challenge.treble",
        ][self as usize])
    }
    pub fn about(self) -> String {
        tr!(
            [
                "challenge.none_about",
                "challenge.homegrown_about",
                "challenge.thrift_about",
                "challenge.youngsters_about",
                "challenge.faithful_about",
                "challenge.summit_about",
                "challenge.treble_about",
            ][self as usize],
            age = crate::text::dec(YOUNG, 1),
            n = LOYAL
        )
    }
    pub fn points(self) -> i32 {
        [0, 250, 400, 250, 300, 800, 600][self as usize]
    }
    /// Some challenges only make sense at the bottom.
    pub fn fits(self, division: usize) -> bool {
        match self {
            Homegrown => division < 3,
            Summit => division == 0,
            _ => true,
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Quest {
    #[default]
    Open,
    Done(usize),
    Failed(usize),
}
/// One line of the final account.
pub struct Entry {
    pub label: String,
    pub count: usize,
    pub points: i32,
}
/// A finished career in the hall of fame.
#[derive(Clone, Serialize, Deserialize)]
pub struct Plaque {
    pub clubs: Vec<usize>,
    pub from: usize,
    pub to: usize,
    pub titles: usize,
    pub cups: usize,
    pub europe: usize,
    pub score: i32,
    pub level: Difficulty,
    pub challenge: Challenge,
    pub done: bool,
    pub seed: u32,
}
pub fn rank(score: i32) -> &'static str {
    let step = [60, 200, 500, 1000, 2000, 4000]
        .iter()
        .filter(|&&s| score >= s)
        .count();
    tr!([
        "rank.groundsman",
        "rank.village",
        "rank.promoter",
        "rank.expert",
        "rank.master",
        "rank.legend",
        "rank.immortal",
    ][step])
}
fn file(base: &Path) -> PathBuf {
    base.with_file_name("hall.json")
}
/// All plaques, the best career first.
pub fn read(base: &Path) -> Vec<Plaque> {
    std::fs::read(file(base))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}
pub fn write(base: &Path, hall: &[Plaque]) -> std::io::Result<()> {
    let path = file(base);
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, serde_json::to_vec(hall)?)?;
    std::fs::rename(tmp, path)
}
impl Chapter {
    fn won_cup(&self) -> bool {
        self.cup == Some(self.club)
    }
    fn won_europe(&self) -> bool {
        self.europe == Some(self.club)
    }
}
impl Game {
    /// Is the player's own rule against this kind of signing?
    pub fn forbids(&self, fee: i32) -> bool {
        self.quest == Quest::Open
            && match self.start.challenge {
                Homegrown => true,
                Thrift => fee > 0,
                _ => false,
            }
    }
    /// Look at the challenge after a season, before clubs change divisions.
    pub(crate) fn judge_season(&mut self) {
        let Some(last) = self.chronicle.last() else {
            return;
        };
        if self.quest != Quest::Open {
            return;
        }
        let tier = division_tier(last.division);
        let champion = last.outcome == Outcome::Champion;
        let up = champion || last.outcome == Outcome::Promoted;
        let done = match self.start.challenge {
            None => return,
            Homegrown => up && tier + 1 >= 3 && tier < TIERS - 1,
            Thrift => champion && tier == TIERS - 1,
            Youngsters => champion && tier >= 3 && self.memory.age() <= YOUNG,
            Faithful => self.chronicle.len() >= LOYAL,
            Summit => last.won_europe(),
            Treble => champion && last.won_cup() && last.won_europe(),
        };
        if done {
            self.quest = Quest::Done(self.year);
            self.tell(crate::week::News::Challenge { done: true });
        }
    }
    /// Loyalty ends with the first new job.
    pub(crate) fn judge_move(&mut self) {
        if self.quest == Quest::Open && matches!(self.start.challenge, Faithful | Summit) {
            self.quest = Quest::Failed(self.year);
            self.tell(crate::week::News::Challenge { done: false });
        }
    }
    fn count(&self, what: impl Fn(&Chapter) -> bool) -> usize {
        self.chronicle.iter().filter(|c| what(c)).count()
    }
    /// What the career has been worth so far, item by item.
    pub fn account(&self) -> Vec<Entry> {
        let mut list = vec![];
        let mut add = |label: String, count: usize, each: i32| {
            if count > 0 {
                list.push(Entry {
                    label,
                    count,
                    points: count as i32 * each,
                });
            }
        };
        add(
            tr!("legacy.europe").into(),
            self.count(Chapter::won_europe),
            300,
        );
        for tier in (0..TIERS).rev() {
            let titles =
                self.count(|c| division_tier(c.division) == tier && c.outcome == Outcome::Champion);
            let worth = [10, 16, 26, 45, 90, 200][tier];
            let league = crate::text::names().tiers[tier].clone();
            add(tr!("legacy.title", league = league), titles, worth);
        }
        add(tr!("legacy.cup").into(), self.count(Chapter::won_cup), 120);
        let up = self.count(|c| {
            c.division < TIERS - 1 && matches!(c.outcome, Outcome::Promoted | Outcome::Champion)
        });
        add(tr!("legacy.promotions").into(), up, 20);
        let top = self.count(|c| division_tier(c.division) == TIERS - 1 && c.place <= 6);
        add(tr!("legacy.top").into(), top, 15);
        let own = self.alumni.iter().filter(|a| a.homegrown && a.games >= 60);
        let here = self
            .club()
            .players
            .iter()
            .filter(|p| p.homegrown && p.at_club(self.manager, true).0 >= 60);
        add(tr!("legacy.youth").into(), own.count() + here.count(), 5);
        add(tr!("legacy.seasons").into(), self.chronicle.len(), 4);
        let sacked = self.stations.iter().filter(|s| s.sacked).count();
        add(tr!("legacy.sacked").into(), sacked, -20);
        if let Quest::Done(_) = self.quest {
            add(
                tr!("legacy.challenge", name = self.start.challenge.name()),
                1,
                self.start.challenge.points(),
            );
        }
        list
    }
    pub fn legacy(&self) -> i32 {
        let sum: i32 = self.account().iter().map(|e| e.points).sum();
        (sum.max(0) as f32 * self.start.level.weight()).round() as i32
    }
    /// Close the book on this career.
    pub fn retire(&mut self) -> Plaque {
        let score = self.legacy();
        self.ended = Some(score);
        self.cards.clear();
        self.dismissed = Option::None;
        let mut clubs: Vec<usize> = self.stations.iter().map(|s| s.club).collect();
        clubs.dedup();
        Plaque {
            clubs,
            from: self.stations.first().map_or(self.year, |s| s.since),
            to: self.year,
            titles: self.count(|c| c.outcome == Outcome::Champion),
            cups: self.count(Chapter::won_cup),
            europe: self.count(Chapter::won_europe),
            score,
            level: self.start.level,
            challenge: self.start.challenge,
            done: matches!(self.quest, Quest::Done(_)),
            seed: self.start.seed,
        }
    }
}
impl Difficulty {
    /// Harder careers count for more.
    pub fn weight(self) -> f32 {
        [0.8, 1., 1.25][self as usize]
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        longrun::{autopilot, skilled},
        market::Answer,
        world::Start,
    };

    fn season(g: &mut Game, division: usize, place: usize, outcome: Outcome) {
        g.chronicle.push(Chapter {
            year: g.year,
            club: g.manager,
            division,
            place,
            points: 60,
            target: 4,
            champions: vec![],
            europe: Option::None,
            cup: Option::None,
            cup_round: Option::None,
            scorer: Option::None,
            outcome,
        });
    }
    #[test]
    fn a_career_is_worth_what_it_has_won() {
        let mut g = Game::new();
        assert_eq!(g.legacy(), 0);
        season(&mut g, 0, 1, Outcome::Champion);
        let village = g.legacy();
        season(&mut g, 5, 1, Outcome::Champion);
        assert!(g.legacy() > village * 4);
        let before = g.legacy();
        g.start.level = Difficulty::Demanding;
        assert!(g.legacy() > before);
        let plaque = g.retire();
        assert_eq!((plaque.titles, plaque.score), (2, g.legacy()));
        assert_eq!(g.ended, Some(plaque.score));
    }
    #[test]
    fn challenges_are_won_and_lost() {
        let game = |challenge| {
            let mut g = Game::create(Start {
                challenge,
                ..Game::new().start
            });
            g.memory.ages = [22. * 11., 11.];
            g
        };
        for (challenge, division, outcome, won) in [
            (Homegrown, 1, Outcome::Champion, false),
            (Homegrown, 2, Outcome::Promoted, true),
            (Thrift, 4, Outcome::Champion, false),
            (Thrift, 5, Outcome::Champion, true),
            (Youngsters, 2, Outcome::Champion, false),
            (Youngsters, 3, Outcome::Champion, true),
            (Treble, 5, Outcome::Champion, false),
        ] {
            let mut g = game(challenge);
            season(&mut g, division, 1, outcome);
            g.judge_season();
            assert_eq!(
                g.quest == Quest::Done(g.year),
                won,
                "{challenge:?} {division}"
            );
        }
        let mut g = game(Youngsters);
        g.memory.ages = [27. * 11., 11.];
        season(&mut g, 3, 1, Outcome::Champion);
        g.judge_season();
        assert_eq!(g.quest, Quest::Open);
        let mut g = game(Treble);
        season(&mut g, 5, 1, Outcome::Champion);
        let last = g.chronicle.last_mut().unwrap();
        last.cup = Some(last.club);
        last.europe = Some(last.club);
        g.judge_season();
        assert_eq!(g.quest, Quest::Done(g.year));
        for (challenge, lost) in [(Faithful, true), (Summit, true), (Thrift, false)] {
            let mut g = game(challenge);
            g.take_over(30);
            assert_eq!(matches!(g.quest, Quest::Failed(_)), lost);
        }
    }
    #[test]
    fn own_rules_bind_the_manager() {
        let mut g = Game::create(Start {
            challenge: Homegrown,
            ..Game::new().start
        });
        assert!(!g.candidates.is_empty());
        let wants = g.candidates[0].wants;
        assert_eq!(g.offer(0, wants), Answer::Impossible);
        g.start.challenge = Thrift;
        assert!(g.forbids(1) && !g.forbids(0));
    }
    #[test]
    fn the_hall_of_fame_survives_a_restart() {
        let base = std::env::temp_dir()
            .join(format!("platzelf-hall-{}", std::process::id()))
            .join("career.json");
        assert!(read(&base).is_empty());
        let plaque = Game::new().retire();
        write(&base, std::slice::from_ref(&plaque)).unwrap();
        assert_eq!(read(&base)[0].seed, plaque.seed);
        std::fs::remove_dir_all(base.parent().unwrap()).unwrap();
    }
    #[test]
    fn only_the_clearest_feast_of_a_season_is_remembered() {
        let mut g = Game::new();
        g.live.ids = [g.manager, g.divisions[0][5]];
        g.midweek = false;
        for (score, kept) in [(6, 0), (8, 8), (7, 8), (9, 9)] {
            g.live.score = [score, 0];
            g.note_match();
            let best = g.memory.greats.last().map_or(0, |m| m.score[0]);
            assert_eq!(best, kept);
            assert!(g.memory.greats.len() <= 1);
        }
    }
    #[test]
    fn a_few_seasons_leave_traces() {
        let mut g = Game::new();
        let first = g.year;
        while g.year < first + 3 {
            skilled(&mut g);
        }
        use crate::chronicle::Mark;
        for mark in [
            Mark::Win,
            Mark::Streak,
            Mark::Crowd,
            Mark::Points,
            Mark::Goals,
        ] {
            assert!(g.memory.record(mark).is_some(), "{mark:?}");
        }
        let young = g.memory.record(Mark::Youngest).unwrap().value;
        assert!(young < g.memory.record(Mark::Oldest).unwrap().value);
        assert!(g.memory.greats.len() <= 12);
        assert!(g.legacy() > 0);
        for a in &g.alumni {
            assert!(!g.whereabouts(a).is_empty());
        }
        // The book is closed: nothing moves any more.
        g.retire();
        let day = g.slot_id();
        autopilot(&mut g);
        assert_eq!(g.slot_id(), day);
    }
}
