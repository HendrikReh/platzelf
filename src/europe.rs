//! A fictional six-country competition. Domestic rounds are the season clock.
//! The continental schedule runs on the intervening midweeks.
use crate::model::{Game, ResultLine, Rng, Team};
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
pub const COUNTRIES: [&str; 6] = [
    "country.germany",
    "country.england",
    "country.spain",
    "country.italy",
    "country.france",
    "country.portugal",
];
pub const MIDWEEK: [usize; 17] = [
    0, 2, 4, 6, 9, 12, 16, 18, 20, 21, 23, 24, 26, 27, 29, 30, 32,
];

#[derive(Default, Clone, Serialize, Deserialize)]
pub struct Europe {
    pub entries: Vec<usize>,
    pub results: Vec<Vec<ResultLine>>,
    pub winners: Vec<usize>,
    pub shootouts: Vec<(usize, usize)>,
}
pub fn stage(i: usize) -> String {
    if i < 8 {
        tr!("stage.league", n = i + 1)
    } else if i == 16 {
        tr!("stage.final").into()
    } else {
        format!(
            "{} · {}",
            tr!([
                "stage.playoffs",
                "stage.last16",
                "stage.quarter",
                "stage.semi"
            ][(i - 8) / 2]),
            tr!(["stage.first_leg", "stage.second_leg"][i % 2])
        )
    }
}
impl Europe {
    pub fn from_tables(tables: &[Vec<usize>]) -> Self {
        let entries = (0..6)
            .flat_map(|i| tables.iter().map(move |t| t[i]))
            .collect();
        Self {
            entries,
            ..Default::default()
        }
    }
    pub fn standings(&self) -> Vec<(usize, [i32; 4])> {
        let mut rows: Vec<_> = self.entries.iter().map(|&id| (id, [0; 4])).collect();
        for r in self.results.iter().take(8).flatten() {
            for j in 0..2 {
                let v = &mut rows.iter_mut().find(|row| row.0 == r.ids[j]).unwrap().1;
                let diff = r.score[j] - r.score[1 - j];
                v[0] += 1;
                v[1] += r.score[j];
                v[2] += diff;
                v[3] += if diff > 0 { 3 } else { i32::from(diff == 0) };
            }
        }
        rows.sort_by_key(|(_, v)| Reverse((v[3], v[2], v[1])));
        rows
    }
    pub fn pairs(&self, k: usize) -> Vec<[usize; 2]> {
        if k < 8 {
            // Alternating edges around even cycles give 4 home and 4 away,
            // without duplicate opponents or domestic ties.
            let step = [1, 2, 3, 5][k / 2];
            let mut used = [false; 36];
            let mut pairs = Vec::new();
            for start in 0..36 {
                if used[start] {
                    continue;
                }
                let mut i = start;
                let mut parity = 0;
                while !used[i] {
                    used[i] = true;
                    let j = (i + step) % 36;
                    if parity == k % 2 {
                        pairs.push([self.entries[i], self.entries[j]]);
                    }
                    i = j;
                    parity ^= 1;
                }
            }
            return pairs;
        }
        if k % 2 == 1 {
            return self.results[k - 1]
                .iter()
                .map(|r| [r.ids[1], r.ids[0]])
                .collect();
        }
        let mut seeds = self.winners.clone();
        if k <= 10 {
            let table = self.standings();
            if k == 8 {
                seeds = table[8..24].iter().map(|r| r.0).collect();
            } else {
                seeds.extend(table[..8].iter().rev().map(|r| r.0));
                seeds.reverse();
            }
        }
        (0..seeds.len() / 2)
            .map(|i| [seeds[seeds.len() - 1 - i], seeds[i]])
            .collect()
    }
    pub fn record(
        &mut self,
        lines: Vec<ResultLine>,
        teams: &[Team],
        year: usize,
        elevens: &[[[usize; 11]; 2]],
    ) {
        let k = self.results.len();
        if k >= 9 && (k % 2 == 1 || k == 16) {
            self.winners.clear();
            for (j, r) in lines.iter().enumerate() {
                let mut diff = r.score[0] - r.score[1];
                if k != 16 {
                    let first = &self.results[k - 1][j];
                    diff += first.score[1] - first.score[0];
                }
                if diff == 0 {
                    // Resolve aggregate ties with a deterministic shootout.
                    let mut rng = Rng((year * 10000 + k * 100 + r.ids[0]) as u64);
                    let goals = crate::cup::shootout(&mut rng, teams, r.ids, &elevens[j]);
                    diff = goals[0] - goals[1];
                    self.shootouts.push((k, r.ids[usize::from(diff < 0)]));
                }
                self.winners.push(r.ids[usize::from(diff < 0)]);
            }
        }
        self.results.push(lines);
    }
}
impl Game {
    pub fn competition(&self) -> String {
        if let Some(round) = self.cup_round().filter(|_| self.midweek) {
            format!(
                "{}   /   {}",
                tr!("competition.cup"),
                crate::cup::round_name(round)
            )
        } else if self.continental() {
            format!(
                "{}   /   {}",
                tr!("competition.europe"),
                stage(self.midweek_round().unwrap_or(0))
            )
        } else {
            format!(
                "{}   /   {}",
                self.league_name(),
                tr!("match.day_number", n = self.round().unwrap_or(self.day) + 1)
            )
        }
    }
    pub fn league_name(&self) -> &'static str {
        crate::world::division_name(self.league())
    }
}

pub fn name(id: usize) -> &'static str {
    if id < crate::world::GERMANS {
        &crate::text::names().germany[id]
    } else {
        &crate::text::names().abroad[id - crate::world::GERMANS]
    }
}

impl Game {
    /// Keep a separate disciplinary ledger for each competition. The active
    /// one is always the one used by lineup, substitutions and the roster.
    pub fn switch_competition(&mut self) {
        for player in self.teams.iter_mut().flat_map(|t| &mut t.players) {
            std::mem::swap(&mut player.ban, &mut player.other_ban);
            std::mem::swap(&mut player.yellow, &mut player.other_yellow);
            std::mem::swap(&mut player.red, &mut player.other_red);
        }
    }
}
