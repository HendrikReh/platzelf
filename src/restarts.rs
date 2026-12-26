//! Resolve restarts at a stoppage, using only eligible players on the pitch.
use crate::{model::Team, pitch::Match, profile::Profile};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Restart {
    FreeKick,
    Penalty,
    Corner,
    ThrowIn,
    Header,
}
use Restart::*;
pub const EVENTS: [Restart; 5] = [FreeKick, Penalty, Corner, ThrowIn, Header];
impl Restart {
    pub fn label(self) -> &'static str {
        match self {
            FreeKick => "Freistoß",
            Penalty => "Elfmeter",
            Corner => "Ecke",
            ThrowIn => "Einwurf",
            Header => "Kopfball",
        }
    }
    pub fn rating(self, p: &Profile) -> f32 {
        match self {
            FreeKick => p.free_kick,
            Penalty => p.penalty,
            Corner => p.corner,
            ThrowIn => p.throw_in,
            Header => p.aerial(),
        }
    }
}
impl Match {
    pub fn specialist(
        &self,
        teams: &[Team],
        side: usize,
        kind: Restart,
        exclude: Option<usize>,
    ) -> usize {
        let team = &teams[self.ids[side]];
        (1..11)
            .filter(|&i| self.line[side][i] != 99 && Some(i) != exclude)
            .max_by_key(|&i| {
                let p = self.line[side][i];
                let fresh = 0.8 + self.stats[side][p].fit * 0.002;
                (kind.rating(&team.players[p].profile) * fresh * 100.) as u32
            })
            .expect("at least seven players remain")
    }
    pub fn keeper(&self, teams: &[Team], s: usize) -> f32 {
        let id = self.line[s][0];
        let team = &teams[self.ids[s]];
        if id == 99 {
            10.
        } else {
            team.players[id].profile.save() * (0.78 + self.stats[s][id].fit * 0.0022)
        }
    }
    fn note(&mut self, teams: &[Team], s: usize, i: usize, kind: Restart) {
        let id = self.line[s][i];
        self.stats[s][id].restarts[kind as usize] += 1;
        self.event(
            s,
            kind.label(),
            format!("#{} {}", id + 1, teams[self.ids[s]].players[id].name),
        );
    }
    pub fn restart(
        &mut self,
        teams: &[Team],
        managed: Option<usize>,
        s: usize,
        kind: Restart,
        distance: f32,
    ) {
        let b = 1 - s;
        let slot = self.specialist(teams, s, kind, None);
        self.note(teams, s, slot, kind);
        let team = &teams[self.ids[s]];
        let id = self.line[s][slot];
        let quality = kind.rating(&team.players[id].profile);
        let gk = self.keeper(teams, b);
        match kind {
            Penalty => {
                let conversion = (0.73 + (quality - gk) * 0.0035).clamp(0.45, 0.93);
                self.shoot(teams, managed, slot, 0.73, conversion, "Elfmeter");
            }
            FreeKick if distance <= 30. && self.rng.unit() < 0.65 => {
                let xg = (0.055 + (27. - distance) * 0.005).clamp(0.025, 0.14);
                let chance = (xg + (quality - gk) * 0.0016).clamp(0.015, 0.3);
                self.shoot(teams, managed, slot, xg, chance, "Freistoß");
            }
            Corner => {
                let target = self.specialist(teams, s, Header, Some(slot));
                let marker = self.specialist(teams, b, Header, None);
                let attacker = team.players[self.line[s][target]].profile.aerial();
                let defender = teams[self.ids[b]].players[self.line[b][marker]]
                    .profile
                    .aerial();
                let claims = self.line[b]
                    .first()
                    .and_then(|&id| teams[self.ids[b]].players.get(id))
                    .map_or(0., |p| p.profile.command);
                let delivery = (0.29 - (claims - 60.) * 0.002
                    + (quality - 60.) * 0.004
                    + (attacker - defender) * 0.006)
                    .clamp(0.08, 0.65);
                if self.rng.unit() < delivery {
                    self.note(teams, s, target, Header);
                    let xg = 0.09;
                    let chance = (xg + (attacker - gk) * 0.0015).clamp(0.02, 0.25);
                    self.shoot(teams, managed, target, xg, chance, "Kopfball");
                } else {
                    self.owner = b;
                    self.slot = marker;
                }
            }
            FreeKick | ThrowIn => {
                let keep = if kind == ThrowIn { 0.72 } else { 0.87 };
                self.owner = if self.rng.unit() < keep + (quality - 60.) * 0.003 {
                    s
                } else {
                    b
                };
                // A short restart targets a teammate close to the stoppage.
                let side = self.owner;
                self.slot = (1..11)
                    .filter(|&i| self.line[side][i] != 99 && (side != s || i != slot))
                    .min_by_key(|&i| {
                        (crate::pitch::distance(self.pos[side][i], self.ball) * 100.) as u32
                    })
                    .unwrap();
            }
            Header => unreachable!("headers follow a delivery"),
        }
    }

    /// Keep goal attribution, tactical spells and the shot totals on the same event path.
    pub fn shoot(
        &mut self,
        teams: &[Team],
        managed: Option<usize>,
        slot: usize,
        xg: f32,
        chance: f32,
        description: &str,
    ) {
        let s = self.owner;
        let b = 1 - s;
        let team = &teams[self.ids[s]];
        let id = self.line[s][slot];
        let player = &team.players[id];
        if managed.is_some() {
            use crate::analysis::{Action, Kind};
            let at = match description {
                "Elfmeter" => crate::pitch::mirror([94., 34.], s),
                "Kopfball" => crate::pitch::mirror([97., 34.], s),
                _ => self.ball,
            };
            self.actions
                .push(Action::new(Kind::Chance, s, id, self, at));
        }
        self.shots[s] += 1;
        self.xg[s] += xg;
        if let Some(side) = managed {
            self.spells.last_mut().unwrap().xg[usize::from(s != side)] += xg;
        }
        if self.rng.unit() < chance.clamp(0., 0.97) {
            self.score[s] += 1;
            self.stats[s][id].goals += 1;
            self.event(
                s,
                "Tor",
                format!(
                    "#{} {}  ·  {} – {}",
                    id + 1,
                    player.name,
                    self.score[0],
                    self.score[1]
                ),
            );
            self.reset(teams);
            self.slot = self.nearest(b, self.ball);
        } else {
            self.event(s, "Schuss", format!("{} · {}", player.name, description));
            self.slot = if self.line[b][0] == 99 {
                self.nearest(b, self.ball)
            } else {
                0
            };
        }
        self.owner = b;
    }
}
