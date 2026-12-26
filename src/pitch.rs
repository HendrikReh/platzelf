use crate::analysis::Spell;
use crate::analysis::{Action, Kind};
use crate::model::{Rng, Team};
use crate::restarts::Restart;

use serde::{Deserialize, Serialize};

pub type Point = [f32; 2];
pub fn distance(a: Point, b: Point) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
pub fn mirror(p: Point, side: usize) -> Point {
    if side == 0 {
        p
    } else {
        [105. - p[0], 68. - p[1]]
    }
}
pub fn base(shape: usize, slot: usize, side: usize) -> Point {
    let (x, y) = match shape {
        1 => (
            [4., 15., 12., 12., 15., 30., 26., 30., 44., 47., 44.],
            [34., 8., 25., 43., 60., 16., 34., 52., 9., 34., 59.],
        ),
        2 => (
            [4., 13., 12., 13., 27., 31., 26., 31., 27., 45., 45.],
            [34., 15., 34., 53., 6., 20., 34., 48., 62., 24., 44.],
        ),
        _ => (
            [4., 15., 12., 12., 15., 30., 27., 27., 30., 45., 45.],
            [34., 8., 25., 43., 60., 8., 25., 43., 60., 24., 44.],
        ),
    };
    mirror([x[slot], y[slot]], side)
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Stat {
    #[serde(default)]
    pub pressure_losses: u16,
    #[serde(default)]
    pub motion: crate::movement::Motion,
    pub fit: f32,
    pub start: f32,
    pub meters: f32,
    pub seconds: u32,
    pub yellow: u16,
    pub sent: bool,
    pub goals: u16,
    pub heat: Vec<u16>,
    #[serde(default)]
    pub restarts: [u16; 5],
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Event {
    pub second: u32,
    pub side: usize,
    pub label: String,
    pub detail: String,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Match {
    #[serde(default)]
    pub european: bool,
    #[serde(default)]
    pub actions: Vec<Action>,
    #[serde(default)]
    pub pressured: Option<(usize, usize)>,
    pub ids: [usize; 2],
    pub time: u32,
    pub score: [i32; 2],
    pub line: [[usize; 11]; 2],
    pub stats: [Vec<Stat>; 2],
    pub pos: [[Point; 11]; 2],
    pub ball: Point,
    pub owner: usize,
    pub slot: usize,
    pub possession: [u32; 2],
    pub shots: [u32; 2],
    pub xg: [f32; 2],
    pub fouls: [u32; 2],
    pub passes: [u32; 2],
    pub subs: [u8; 2],
    pub log: Vec<Event>,
    #[serde(default)]
    pub spells: Vec<Spell>,
    pub ticket: i32,
    pub crowd: i32,
    pub upper: bool,
    pub(crate) rng: Rng,
}
impl Match {
    pub fn new(ids: [usize; 2], teams: &[Team], seed: u64, upper: bool) -> Self {
        let mut rng = Rng(seed);
        let mut m = Self {
            ids,
            european: false,
            actions: vec![],
            pressured: None,
            time: 0,
            score: [0; 2],
            line: ids.map(|i| teams[i].lineup()),
            stats: ids.map(|i| {
                teams[i]
                    .players
                    .iter()
                    .map(|p| Stat {
                        fit: p.fitness,
                        start: p.fitness,
                        heat: vec![0; 4 * 15 * 10],
                        ..Default::default()
                    })
                    .collect()
            }),
            pos: [[[0.; 2]; 11]; 2],
            ball: [52.5, 34.],
            owner: 0,
            slot: 9,
            shots: [0; 2],
            xg: [0.; 2],
            fouls: [0; 2],
            passes: [0; 2],
            possession: [0; 2],
            subs: [0; 2],
            log: vec![],
            spells: vec![],
            ticket: teams[ids[0]].price,
            crowd: (215 + (rng.next() % 136) as i32 - 17 * teams[ids[0]].price
                + if upper { 130 } else { 0 })
            .max(50),
            upper,
            rng,
        };
        if teams[ids[0]].pro {
            m.crowd = 42000 + (m.rng.next() % 11000) as i32 - teams[ids[0]].price * 240;
        }
        m.reset(teams);
        m
    }
    pub fn reset(&mut self, teams: &[Team]) {
        self.pos =
            std::array::from_fn(|s| std::array::from_fn(|i| base(teams[self.ids[s]].shape, i, s)));
        self.ball = [52.5, 34.];
    }
    pub fn event(&mut self, side: usize, label: &str, detail: String) {
        self.log.push(Event {
            second: self.time,
            side,
            label: label.into(),
            detail,
        })
    }
    pub fn swap(&mut self, s: usize, out: usize, p: usize, teams: &[Team]) -> bool {
        let t = &teams[self.ids[s]];
        let old = self.line[s][out];
        if self.time >= 5400
            || old == 99
            || old == p
            || p >= t.players.len()
            || t.players[p].ban > 0
        {
            return false;
        }
        if let Some(i) = self.line[s].iter().position(|&id| id == p) {
            self.line[s].swap(i, out);
        } else {
            if self.stats[s][p].seconds > 0 || self.stats[s][p].sent || self.subs[s] >= 5 {
                return false;
            }
            if self.time > 0 {
                self.subs[s] += 1;
                self.event(
                    s,
                    "Wechsel",
                    format!("{} für {}", t.players[p].name, t.players[old].name),
                );
                // A substitute taken off at the very same stoppage cannot return.
                self.stats[s][old].seconds = self.stats[s][old].seconds.max(1);
            }
            self.line[s][out] = p;
        }
        true
    }
    fn auto_sub(&mut self, s: usize, teams: &[Team]) {
        let t = &teams[self.ids[s]];
        let Some(slot) = (1..11)
            .filter(|&i| self.line[s][i] != 99)
            .min_by_key(|&i| self.stats[s][self.line[s][i]].fit as u32)
        else {
            return;
        };
        let candidate = (0..t.players.len())
            .filter(|&p| {
                !self.line[s].contains(&p)
                    && self.stats[s][p].seconds == 0
                    && t.players[p].ban == 0
                    && t.players[p].role != "TW"
            })
            .max_by_key(|&p| t.players[p].rating(t.shape, slot) as u16);
        if let Some(p) = candidate {
            self.swap(s, slot, p, teams);
        }
    }
    pub fn until(&mut self, end: u32, teams: &[Team], manager: Option<usize>) {
        while self.time < end.min(5400) {
            self.step(teams, manager)
        }
    }
    pub(crate) fn nearest(&self, s: usize, to: Point) -> usize {
        (0..11)
            .filter(|&i| self.line[s][i] != 99)
            .min_by(|&a, &b| distance(self.pos[s][a], to).total_cmp(&distance(self.pos[s][b], to)))
            .unwrap()
    }
    fn step(&mut self, teams: &[Team], manager: Option<usize>) {
        if self.time == 2700 {
            self.reset(teams);
            self.pressured = None;
            for st in self.stats.iter_mut().flatten() {
                st.motion.speed = 0.;
                st.motion.burst = 0.;
                st.motion.sprinting = false;
            }
            self.owner = 1;
            self.slot = self.nearest(1, self.ball)
        }
        self.time += 1;
        if matches!(self.time, 3600 | 4230 | 4800) {
            for s in 0..2 {
                if Some(self.ids[s]) != manager || teams[self.ids[s]].delegate {
                    self.auto_sub(s, teams)
                }
            }
        }
        let a = self.owner;
        let b = 1 - a;
        let managed = manager.and_then(|id| self.ids.iter().position(|&team| team == id));
        if let Some(side) = managed {
            Spell::begin(
                &mut self.spells,
                &teams[self.ids[side]],
                self.time - 1,
                a == side,
            );
        }
        self.possession[a] += 1;
        let marker = self.nearest(b, self.ball);
        let phase = self.time as f32;
        // All coordinates are metres. Each side makes decisions in its attacking frame.
        for s in 0..2 {
            let t = &teams[self.ids[s]];
            let ball = mirror(self.ball, s);
            let bias = (t.plan as f32 - 1.) * 5.;
            for i in 0..11 {
                let p = self.line[s][i];
                if p == 99 {
                    continue;
                }
                let st = &mut self.stats[s][p];
                let [x, y] = base(t.shape, i, 0);
                let mut target = if i == 0 {
                    [2. + ball[0] * 0.07, 34. + (ball[1] - 34.) * 0.16]
                } else {
                    [
                        x * 1.13 + 0.49 * (ball[0] - 26.) + if a == s { 10. } else { -10. } + bias,
                        y * 0.79 + ball[1] * 0.21,
                    ]
                };
                let carrier = s == a && i == self.slot;
                let chase = s == b && i == marker;
                if carrier {
                    let here = mirror(self.pos[s][i], s);
                    target = [if i == 0 { 10. } else { 103. }, here[1] * 0.58 + 34. * 0.42];
                } else if chase {
                    target = ball
                } else if s == a
                    && ball[0] > 47.
                    && i > 0
                    && let Some(run) = t.runs[i]
                {
                    // A trained run overrides the usual support position in attack.
                    let weight = 0.48
                        + 0.014 * t.practice as f32
                        + 0.0018 * t.players[p].dev.familiarity
                        + 0.002 * t.players[p].profile.positioning;
                    for k in 0..2 {
                        target[k] += (run[k] - target[k]) * weight;
                    }
                } else {
                    let w = phase * 0.32 + p as f32 * 11.;
                    target[0] += w.sin() * 3.;
                    target[1] += (w * 1.3).cos() * 3.;
                }
                let goal = mirror([target[0].clamp(1., 104.), target[1].clamp(2., 66.)], s);
                let loc = &mut self.pos[s][i];
                let profile = &t.players[p].profile;
                let gap = distance(*loc, goal);
                let forward = mirror(*loc, s)[0] < target[0];
                // Commit to longer supporting runs only when space opens in attack.
                let breakaway = i > 0
                    && gap > 11.
                    && ((s == a && forward && ball[0] > 35.)
                        || (s != a && !forward && ball[0] < 65.));
                // Stagger the windows for explosive runs so a change of possession
                // doesn't make an entire line sprint in lockstep.
                let window = ((self.time / 6 * 37 + i as u32 * 17 + p as u32 * 23) % 100) as f32;
                let [support, fast, burst] = crate::movement::movement_plan(
                    crate::model::ROLES[t.shape][i],
                    t.pro,
                    self.upper,
                    self.european,
                );
                let pace = if chase {
                    4.4 + (profile.anticipation - 60.) * 0.018 + t.press as f32 * 0.85
                } else if carrier {
                    if gap > 28. && window < 17. { 4.3 } else { 1.72 }
                } else if breakaway {
                    if window < burst + if t.runs[i].is_some() { 4. } else { 0. } {
                        6.6 + profile.positioning * 0.026
                    } else if window < fast {
                        6.35
                    } else if !t.pro && !self.upper {
                        3.1
                    } else {
                        4.25
                    }
                } else {
                    support
                };
                let sprint = st.advance(loc, goal, pace, profile);
                let cell = (loc[0] / 7.) as usize + 15 * (loc[1] / 6.8) as usize;
                let layer = usize::from(self.time > 2700) * 2 + usize::from(s != a);
                st.heat[layer * 150 + cell] += 1;
                if managed == Some(s) && i != 0 {
                    self.spells.last_mut().unwrap().positions[cell] += 1;
                }
                if sprint && manager.is_some() {
                    let at = *loc;
                    self.actions.push(Action::new(Kind::Sprint, s, p, self, at));
                }
            }
        }
        self.ball = self.pos[a][self.slot];
        if !self.time.is_multiple_of(6) {
            return;
        }
        let att = &teams[self.ids[a]];
        let def = &teams[self.ids[b]];
        let p = self.line[a][self.slot];
        let received = self.pressured.take() == Some((a, p));
        let shooter = &att.players[p];
        let fresh = 0.7 + self.stats[a][p].fit * 0.003;
        let control = &shooter.profile;
        let foot = control.action_foot(mirror(self.ball, a)[1]);
        let near = self.nearest(b, self.ball);
        let q = self.line[b][near];
        let gap = distance(self.pos[b][near], self.ball);
        let pressure = if gap < 5. {
            0.10 + (def.players[q].profile.positioning - 60.) * 0.0007
        } else {
            0.
        };
        let goal = mirror([105., 34.], a);
        let d = distance(self.ball, goal);
        if d < 27. && self.rng.unit() < 0.042 + (24. - d) * 0.00225 {
            let gk = self.keeper(teams, b);
            let angle = (goal[0] - self.ball[0]).abs() / d.max(0.1);
            let keeper_gap = distance(self.pos[b][0], goal);
            let xg = ((29. - d) * 0.0094 * (0.48 + angle * 0.52)
                + (keeper_gap - 4.).clamp(-4., 8.) * 0.003
                - pressure * 0.32)
                .clamp(0.018, 0.43);
            let skill = (control.finishing * 0.75 + control.composure * 0.25) * fresh;
            let chance = (xg + (skill * 0.7 + foot * 0.3 - gk) * 0.0015).clamp(0.012, 0.52);
            let before = self.score[a];
            self.shoot(teams, managed, self.slot, xg, chance, &format!("{d:.0} m"));
            if self.score[a] == before && self.rng.unit() < 0.32 {
                self.owner = a;
                self.restart(teams, managed, a, Restart::Corner, d);
            }
            return;
        }
        let opponent = &def.players[q].profile;
        let tackle =
            opponent.tackling * (0.75 + 0.0025 * self.stats[b][q].fit) + opponent.contact();
        let in_box = mirror(self.ball, a)[0] >= 88.5 && (self.ball[1] - 34.).abs() <= 20.16;
        if gap < 6.
            && near != 0
            && self.line[b].iter().filter(|&&id| id != 99).count() > 7
            && self.rng.unit()
                < (0.021 + def.press as f32 * 0.006 + (60. - tackle) * 0.00015)
                    * if in_box { 0.12 } else { 1. }
        {
            self.fouls[b] += 1;
            if self.rng.unit() < 0.18 {
                let st = &mut self.stats[b][q];
                let direct = self.rng.unit() < 0.03;
                if !direct {
                    st.yellow += 1
                }
                st.sent = direct || st.yellow == 2;
                let card = if direct {
                    "Rot"
                } else if st.sent {
                    "Gelb-Rot"
                } else {
                    "Gelb"
                };
                if st.sent {
                    self.line[b][near] = 99
                }
                self.event(b, card, def.players[q].name.clone());
            }
            self.restart(
                teams,
                managed,
                a,
                if in_box {
                    Restart::Penalty
                } else {
                    Restart::FreeKick
                },
                d,
            );
            return;
        }
        let security = if received || gap < 5. {
            (control.touch * 0.32
                + control.dribbling * 0.23
                + foot * 0.15
                + control.composure * 0.15
                + control.awareness * 0.15)
                * fresh
                + control.contact()
        } else {
            (control.passing * 0.65 + foot * 0.2 + control.decision * 0.15) * fresh
        };
        let loss = 0.16 + pressure + def.press as f32 * 0.025 + (tackle - security) * 0.0017
            - (if self.upper { 0.03 } else { 0. });
        if self.slot != 0 && self.rng.unit() < loss.clamp(0.045, 0.55) {
            if manager.is_some() {
                self.actions
                    .push(Action::new(Kind::Loss, a, p, self, self.ball));
                if received {
                    self.stats[a][p].pressure_losses += 1;
                }
            }
            if (self.ball[1] - 34.).abs() > 18. && self.rng.unit() < 0.38 {
                self.restart(teams, managed, b, Restart::ThrowIn, d);
                return;
            }
            if manager.is_some() && gap < 5. {
                self.actions
                    .push(Action::new(Kind::Press, b, q, self, self.ball));
            }
            self.owner = b;
            self.slot = near;
            return;
        }
        // Score passing lanes by progress, distance, nearby defenders and the receiver's role.
        let mut best = f32::MIN;
        let mut pick = self.slot;
        for i in 1..11 {
            let id = self.line[a][i];
            if i == self.slot || id == 99 {
                continue;
            }
            let target = self.pos[a][i];
            let dist = distance(self.ball, target);
            let space = distance(target, self.pos[b][self.nearest(b, target)]).min(12.);
            let delivery = if self.slot == 0 {
                control.distribution
            } else if (self.ball[1] - 34.).abs() > 18. && (target[1] - 34.).abs() < 14. {
                control.crossing
            } else {
                control.passing
            };
            let score = self.rng.unit() * (34. - control.decision * 0.18)
                + space * (0.34 + control.awareness * 0.006)
                + (d - distance(target, goal)) * (0.18 + 0.12 * att.plan as f32)
                - (dist - 17.).abs() * (0.72 + (60. - delivery) * 0.003)
                + att.players[id].profile.anticipation * 0.11;
            if score > best {
                pick = i;
                best = score;
            }
        }
        let at = self.pos[a][pick];
        if manager.is_some() && received && mirror(at, a)[0] > mirror(self.ball, a)[0] + 5. {
            self.actions
                .push(Action::new(Kind::Exit, a, p, self, self.ball));
        }
        if distance(at, self.pos[b][self.nearest(b, at)]) < 5. {
            let id = self.line[a][pick];
            self.pressured = Some((a, id));
            if manager.is_some() {
                self.actions
                    .push(Action::new(Kind::Receive, a, id, self, at));
            }
        }
        self.passes[a] += 1;
        self.slot = pick;
    }
}
