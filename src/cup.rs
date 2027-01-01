//! One knockout cup for all ninety German clubs, from the village pitch to the big stadium.
use crate::{
    club::round_sum,
    model::{Game, ResultLine, Rng, Team},
    pitch::Match,
    week::News,
    world::TIERS,
};
use serde::{Deserialize, Serialize};

/// Free midweeks of the season, one for each round.
pub const DAYS: [usize; 7] = [1, 5, 10, 14, 19, 25, 31];
/// Money for taking part in each round, and for winning the final.
pub const PRIZES: [i32; 7] = [600, 2_500, 9_000, 45_000, 250_000, 900_000, 2_000_000];
pub const TITLE: i32 = 3_500_000;
/// The lowest clubs play a first round, so that sixty-four are left for the second.
const ENTRANTS: usize = 52;

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Shootout {
    pub round: usize,
    pub ids: [usize; 2],
    pub goals: [i32; 2],
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Cup {
    /// Pairs of every round drawn so far. The smaller club plays at home.
    pub pairs: Vec<Vec<[usize; 2]>>,
    pub results: Vec<Vec<ResultLine>>,
    pub shootouts: Vec<Shootout>,
    /// Clubs that enter in the second round.
    pub byes: Vec<usize>,
}
/// Penalties after a draw. Takers in order of their quality, at least five each.
pub fn shootout(
    rng: &mut Rng,
    teams: &[Team],
    ids: [usize; 2],
    eleven: &[[usize; 11]; 2],
) -> [i32; 2] {
    let sides = [0, 1].map(|side| {
        let t = &teams[ids[side]];
        let line = &eleven[side];
        let mut takers: Vec<f32> = line
            .iter()
            .filter_map(|&id| t.players.get(id))
            .map(|p| p.profile.penalty)
            .collect();
        takers.sort_by(|a, b| b.total_cmp(a));
        let keeper = t.players.get(line[0]).map_or(10., |p| p.profile.save());
        (takers, keeper)
    });
    let mut goals = [0; 2];
    for kick in 0..100 {
        for side in 0..2 {
            let takers = &sides[side].0;
            let chance = 0.73 + (takers[kick % takers.len()] - sides[1 - side].1) * 0.003;
            goals[side] += i32::from(rng.unit() < chance);
            // Nobody takes a kick that cannot change anything.
            let left = |s: usize| 4_i32.saturating_sub(kick as i32) + i32::from(s > side);
            if kick < 5
                && (goals[0] > goals[1] + left(1).max(0) || goals[1] > goals[0] + left(0).max(0))
            {
                return goals;
            }
        }
        if kick >= 4 && goals[0] != goals[1] {
            break;
        }
    }
    if goals[0] == goals[1] {
        goals[0] += 1;
    }
    goals
}
pub fn round_name(round: usize) -> &'static str {
    tr!([
        "cup.round1",
        "cup.round2",
        "cup.round3",
        "cup.last16",
        "cup.quarter",
        "cup.semi",
        "cup.final",
    ][round.min(6)])
}
impl Cup {
    /// Draw the first round among the clubs at the bottom of the pyramid.
    pub fn new(divisions: &[Vec<usize>], r: &mut Rng) -> Self {
        let order: Vec<usize> = divisions[..TIERS].iter().flatten().copied().collect();
        let mut low = order[..ENTRANTS].to_vec();
        r.shuffle(&mut low);
        Self {
            pairs: vec![low.chunks(2).map(|p| [p[0], p[1]]).collect()],
            byes: order[ENTRANTS..].to_vec(),
            ..Default::default()
        }
    }
    pub fn winner_of(&self, round: usize, line: &ResultLine) -> usize {
        let gap = match line.score[0] - line.score[1] {
            0 => self
                .shootouts
                .iter()
                .find(|s| s.round == round && s.ids == line.ids)
                .map_or(1, |s| s.goals[0] - s.goals[1]),
            gap => gap,
        };
        line.ids[usize::from(gap < 0)]
    }
    pub fn winner(&self) -> Option<usize> {
        let last = self.results.get(6)?.first()?;
        Some(self.winner_of(6, last))
    }
    /// The last round a club has reached, and whether it is still in.
    pub fn progress(&self, club: usize) -> Option<(usize, bool)> {
        let round = (0..self.pairs.len())
            .rev()
            .find(|&k| self.pairs[k].iter().any(|p| p.contains(&club)));
        let Some(round) = round else {
            return self.byes.contains(&club).then_some((1, true));
        };
        let alive = self
            .results
            .get(round)
            .and_then(|r| r.iter().find(|l| l.ids.contains(&club)))
            .is_none_or(|l| self.winner_of(round, l) == club);
        Some((round, alive))
    }
    fn record(
        &mut self,
        lines: Vec<ResultLine>,
        elevens: &[[[usize; 11]; 2]],
        teams: &[Team],
        r: &mut Rng,
    ) {
        let round = self.results.len();
        for (line, eleven) in lines.iter().zip(elevens) {
            if line.score[0] == line.score[1] {
                self.shootouts.push(Shootout {
                    round,
                    ids: line.ids,
                    goals: shootout(r, teams, line.ids, eleven),
                });
            }
        }
        let mut through: Vec<usize> = lines.iter().map(|l| self.winner_of(round, l)).collect();
        self.results.push(lines);
        if round == 6 {
            return;
        }
        r.shuffle(&mut through);
        if round == 0 {
            // Every winner of the first round meets one of the bigger clubs.
            let mut big = std::mem::take(&mut self.byes);
            r.shuffle(&mut big);
            let rest = big.split_off(through.len());
            through = through
                .into_iter()
                .zip(big)
                .flat_map(|(a, b)| [a, b])
                .collect();
            through.extend(rest);
        }
        let mut pairs: Vec<[usize; 2]> = through.chunks(2).map(|p| [p[0], p[1]]).collect();
        for p in &mut pairs {
            if round < 5 && teams[p[1]].tier < teams[p[0]].tier {
                p.reverse();
            }
        }
        self.pairs.push(pairs);
    }
}
impl Game {
    pub fn cup_round(&self) -> Option<usize> {
        DAYS.iter().position(|&d| d == self.day)
    }
    /// A small club sells more tickets when a big one comes.
    pub(crate) fn cup_crowd(&self, m: &mut Match) {
        let [home, away] = m.ids.map(|id| &self.teams[id]);
        let gap = away.tier.saturating_sub(home.tier) as f32;
        m.crowd = (m.crowd as f32 * (1. + 0.55 * gap)) as i32;
        if self.cup_round() == Some(6) {
            m.support = 0.;
            m.crowd = m.crowd.max(42_000);
        }
    }
    pub(crate) fn cup_record(&mut self, lines: Vec<ResultLine>, elevens: &[[[usize; 11]; 2]]) {
        let round = self.cup.results.len();
        let own = lines
            .iter()
            .find(|l| l.ids.contains(&self.manager))
            .copied();
        self.cup.record(lines, elevens, &self.teams, &mut self.rng);
        let Some(line) = own else {
            return;
        };
        let other = line.ids[usize::from(line.ids[0] == self.manager)];
        let won = self.cup.winner_of(round, &line) == self.manager;
        let gap = self.teams[other].tier as f32 - self.club().tier as f32;
        self.pay(PRIZES[round], |b| &mut b.prizes);
        let b = &mut self.board;
        if won {
            b.trust = (b.trust + 2. + 2. * gap.max(0.)).min(100.);
            self.fame = (self.fame + 0.4 + gap.max(0.)).min(100.);
        } else if gap < 0. {
            b.trust = (b.trust + 2. * gap).max(0.);
        }
        if won && round == 6 {
            self.pay(TITLE, |b| &mut b.prizes);
            self.board.trust = (self.board.trust + 15.).min(100.);
            self.fame = (self.fame + 6.).min(100.);
        }
        self.tell(News::Cup {
            club: other,
            round,
            won,
        });
    }
    /// All prize money of the manager's cup season so far.
    pub fn cup_money(&self) -> i32 {
        let won = self.cup.winner() == Some(self.manager);
        (0..self.cup.results.len())
            .filter(|&k| self.cup.pairs[k].iter().any(|p| p.contains(&self.manager)))
            .map(|k| PRIZES[k])
            .sum::<i32>()
            + if won { round_sum(TITLE as f32) } else { 0 }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::longrun::autopilot;

    #[test]
    fn ninety_clubs_play_for_one_cup() {
        let mut g = Game::new();
        assert!(DAYS.iter().all(|d| !crate::europe::MIDWEEK.contains(d)));
        assert_eq!(g.cup.progress(0), Some((0, true)));
        let mut own = 0;
        while !g.last_day() {
            if g.midweek {
                assert!(g.cup_round().is_some() && !g.live.european);
                own += 1;
            }
            let before = (g.club().points, g.cup.results.len(), g.midweek);
            autopilot(&mut g);
            if before.2 {
                assert_eq!(g.club().points, before.0);
                assert!(g.cup.results.len() > before.1);
            }
        }
        let sizes: Vec<_> = g.cup.results.iter().map(Vec::len).collect();
        assert_eq!(sizes, [26, 32, 16, 8, 4, 2, 1]);
        let mut seen: Vec<usize> = g.cup.results[..2]
            .iter()
            .flatten()
            .flat_map(|l| l.ids)
            .collect();
        seen.sort();
        seen.dedup();
        assert_eq!(seen, (0..90).collect::<Vec<_>>());
        for (k, round) in g.cup.results.iter().enumerate() {
            for line in round {
                let winner = g.cup.winner_of(k, line);
                let next = g.cup.pairs.get(k + 1);
                assert!(next.is_none_or(|n| n.iter().filter(|p| p.contains(&winner)).count() == 1));
                if line.score[0] == line.score[1] {
                    let s = g
                        .cup
                        .shootouts
                        .iter()
                        .find(|s| s.ids == line.ids && s.round == k);
                    assert!(s.is_some_and(|s| s.goals[0] != s.goals[1]));
                }
            }
        }
        let winner = g.cup.winner().unwrap();
        assert!(g.teams[winner].tier >= 3);
        assert!(own >= 1 && g.cup_money() >= PRIZES[0]);
        assert_eq!(g.cup.progress(winner), Some((6, true)));
        autopilot(&mut g);
        assert_eq!(g.chronicle[0].cup, Some(winner));
        assert_eq!(g.cup.pairs.len(), 1);
    }
    #[test]
    fn shootouts_end_when_they_are_decided() {
        let g = Game::new();
        let line = [g.teams[0].lineup(), g.teams[1].lineup()];
        let mut r = Rng(5);
        let mut wins = 0;
        for _ in 0..500 {
            let [a, b] = shootout(&mut r, &g.teams, [0, 1], &line);
            assert_ne!(a, b);
            assert!((a - b).abs() <= 3 && a <= 30);
            wins += usize::from(a > b);
        }
        assert!((170..330).contains(&wins), "{wins}");
    }
}
