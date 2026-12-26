//! A fictional six-country competition. Domestic rounds are the season clock.
//! The continental schedule runs on the intervening midweeks.
use crate::model::{Game, ResultLine, Rng, Team};
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
pub const COUNTRIES: [&str; 6] = [
    "Deutschland",
    "England",
    "Spanien",
    "Italien",
    "Frankreich",
    "Portugal",
];
pub const MIDWEEK: [usize; 17] = [
    0, 2, 4, 6, 9, 12, 16, 18, 20, 21, 23, 24, 26, 27, 29, 30, 32,
];

#[derive(Default, Clone, Serialize, Deserialize)]
pub struct Europe {
    pub entries: Vec<usize>,
    pub results: Vec<Vec<ResultLine>>,
    pub winners: Vec<usize>,
    pub active: bool,
    pub shootouts: Vec<(usize, usize)>,
}
pub fn stage(i: usize) -> String {
    if i < 8 {
        format!("Ligaphase {}", i + 1)
    } else if i == 16 {
        "Finale".into()
    } else {
        format!(
            "{} · {}",
            ["Play-offs", "Achtelfinale", "Viertelfinale", "Halbfinale"][(i - 8) / 2],
            ["Hin", "Rück"][i % 2]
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
                    let sides = [0, 1].map(|side| {
                        let t = &teams[r.ids[side]];
                        let line = &elevens[j][side];
                        let mut v = line
                            .iter()
                            .filter_map(|&id| t.players.get(id))
                            .map(|p| p.profile.penalty)
                            .collect::<Vec<_>>();
                        v.sort_by(|a, b| b.total_cmp(a));
                        let keeper = t.players.get(line[0]).map_or(10., |p| p.profile.save());
                        (v, keeper)
                    });
                    for kick in 0..100 {
                        for side in 0..2 {
                            let shots = &sides[side].0;
                            let prob =
                                0.73 + (shots[kick % shots.len()] - sides[1 - side].1) * 0.003;
                            if rng.unit() < prob {
                                diff += if side == 0 { 1 } else { -1 };
                            }
                        }
                        if kick >= 4 && diff != 0 {
                            break;
                        }
                    }
                    self.shootouts.push((k, r.ids[usize::from(diff < 0)]));
                }
                self.winners.push(r.ids[usize::from(diff < 0)]);
            }
        }
        self.results.push(lines);
    }
}
impl Game {
    pub fn professional(nation: usize, slot: usize) -> Self {
        let mut g = Game::new();
        let mut rng = Rng(4627);
        g.teams = (0..108).map(|i| Team::new(i, &mut rng, true)).collect();
        g.divisions = (0..6).map(|n| (n * 18..n * 18 + 18).collect()).collect();
        g.europe = Some(Europe::from_tables(&g.divisions));
        g.manager = nation * 18 + slot;
        g.live = g.fixture(
            g.fixtures(0)
                .into_iter()
                .find(|p| p.contains(&g.manager))
                .unwrap(),
        );
        g
    }
    pub fn rounds(&self) -> usize {
        if self.europe.is_some() { 34 } else { 22 }
    }
    pub fn continental(&self) -> bool {
        self.europe.as_ref().is_some_and(|e| e.active)
    }
    pub fn midweek(&self) -> Option<usize> {
        self.europe.as_ref()?;
        MIDWEEK.iter().position(|&day| day == self.day)
    }
    pub fn gap(&self, id: usize) -> usize {
        if self.continental() {
            return 4;
        }
        if let (Some(k), Some(e)) = (self.midweek(), &self.europe)
            && e.pairs(k).iter().any(|pair| pair.contains(&id))
        {
            return 3;
        }
        7
    }
    pub fn round_id(&self) -> usize {
        if self.europe.is_none() {
            return self.day + 1;
        }
        self.day
            + 1
            + MIDWEEK.iter().filter(|&&d| d < self.day).count()
            + usize::from(self.continental())
    }
    pub fn competition(&self) -> String {
        if self.continental() {
            format!("Champions League   /   {}", stage(self.midweek().unwrap()))
        } else {
            format!("{}   /   {}. Spieltag", self.league_name(), self.day + 1)
        }
    }
    pub fn league_name(&self) -> &'static str {
        if self.europe.is_some() {
            COUNTRIES[self.league()]
        } else {
            crate::model::LEAGUES[self.league()]
        }
    }
}

pub const ABROAD: [&str; 90] = [
    "FC Kingsbay",
    "SC Oakford",
    "FC Westport",
    "AC Redhill",
    "FC Northwick",
    "SC Ashbrook",
    "FC Millgate",
    "SC Lowmere",
    "FC Blackmoor",
    "FC Rosebank",
    "SC Greenwell",
    "FC Fenleigh",
    "FC Hartlake",
    "FC Eastmere",
    "SC Cliffside",
    "FC Southfold",
    "FC Brightley",
    "FC Ironport",
    "CD Sierra",
    "FC Valnera",
    "UD Mar Azul",
    "CD Robledo",
    "FC Arenas",
    "UD Puerto Sol",
    "CD Brezal",
    "FC Vega Alta",
    "CD Castillo",
    "UD Olivares",
    "FC Torreal",
    "CD Albor",
    "UD Ribera",
    "CD Prado",
    "FC Alcina",
    "UD Viento",
    "CD Palmeras",
    "FC Las Rocas",
    "AC Belloriva",
    "US Portello",
    "FC Valdoro",
    "AC Pontese",
    "US Rocca",
    "FC Montero",
    "AC Rivamara",
    "US Collealto",
    "FC Torrena",
    "AC Castello",
    "US Marina",
    "FC Valverde",
    "AC Borgese",
    "US Pietra",
    "FC Altavilla",
    "AC San Lago",
    "US Vigna",
    "FC Candela",
    "AS Montlac",
    "FC Valmont",
    "US Belrive",
    "SC Pontfort",
    "FC Roselle",
    "AS Hautbois",
    "US Villeroc",
    "FC Merbleue",
    "SC Montdor",
    "AS Beaupré",
    "FC Clairval",
    "US Rosière",
    "AS Boisvert",
    "FC Portneuf",
    "US Bellemer",
    "AS Laroche",
    "SC Rivière",
    "FC Fontvert",
    "SC Valealto",
    "FC Pontemar",
    "CD Alto Sol",
    "SC Monteazul",
    "FC Vilaflor",
    "SC Rio Novo",
    "CD Laranjal",
    "FC Costa Sul",
    "SC Praia",
    "FC Vale Real",
    "CD Pedra",
    "SC Vila Rosa",
    "FC Maralto",
    "CD Ribeira",
    "SC Portela",
    "FC Monteluz",
    "CD Poente",
    "SC Serra",
];

pub fn name(id: usize) -> &'static str {
    if id < 18 {
        crate::model::CLUBS[id]
    } else {
        ABROAD[id - 18]
    }
}

impl Game {
    /// Keep a separate disciplinary ledger for each competition. The active
    /// one is always the one used by lineup, substitutions and the roster.
    pub fn switch_competition(&mut self) {
        let e = self.europe.as_mut().unwrap();
        e.active = !e.active;
        for player in self.teams.iter_mut().flat_map(|t| &mut t.players) {
            std::mem::swap(&mut player.ban, &mut player.other_ban);
            std::mem::swap(&mut player.yellow, &mut player.other_yellow);
            std::mem::swap(&mut player.red, &mut player.other_red);
        }
    }
}
