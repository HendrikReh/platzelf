//! Stable fictional attributes. The player seed never advances the match or season RNG.
use crate::{
    model::{Player, ROLES, Rng},
    training::Drill,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    pub touch: f32,
    pub finishing: f32,
    pub crossing: f32,
    pub anticipation: f32,
    pub positioning: f32,
    pub decision: f32,
    pub awareness: f32,
    pub composure: f32,
    pub reflex: f32,
    pub handling: f32,
    pub command: f32,
    pub distribution: f32,
    pub acceleration: f32,
    pub agility: f32,
    pub repeat: f32,
    pub strength: f32,
    pub jump: f32,
    pub height: u16,
    pub weight: u16,
    pub dribbling: f32,
    pub tackling: f32,
    pub passing: f32,
    pub left_foot: f32,
    pub right_foot: f32,
    pub sprint: f32,
    pub endurance: f32,
    pub heading: f32,
    pub free_kick: f32,
    pub penalty: f32,
    pub corner: f32,
    pub throw_in: f32,
}
impl Player {
    pub fn init_profile(&mut self, club: usize, number: usize) {
        if self.profile.touch == 0. {
            let mut r = Rng(9861 + club as u64 * 100 + number as u64);
            let mut draw = |bias: f32| (self.skill + bias + 32. * (r.unit() - 0.5)).clamp(8., 98.);
            let keeper = if self.role == "TW" { 4. } else { -42. };
            let p = &mut self.profile;
            p.touch = draw(0.);
            p.finishing = draw(if self.role == "ST" { 9. } else { -9. });
            p.crossing = draw(if self.role.starts_with(['L', 'R']) {
                7.
            } else {
                -6.
            });
            p.anticipation = draw(0.);
            p.positioning = draw(0.);
            p.decision = draw(0.);
            p.awareness = draw(0.);
            p.composure = draw(0.);
            p.reflex = draw(keeper);
            p.handling = draw(keeper);
            p.command = draw(keeper);
            p.distribution = draw(keeper);
        }
        if self.profile.acceleration == 0. {
            let mut r = Rng(678213 + club as u64 * 100 + number as u64);
            let mut draw = || (self.skill + 34. * (r.unit() - 0.5)).clamp(15., 98.);
            self.profile.acceleration = draw();
            self.profile.agility = draw();
            self.profile.repeat = draw();
            self.profile.strength = draw();
            self.profile.jump = draw();
        }
        if self.profile.height != 0 {
            return;
        }
        let mut r = Rng(90173 + club as u64 * 100 + number as u64);
        let back = matches!(self.role.as_str(), "IV" | "LV" | "RV");
        let tall = matches!(self.role.as_str(), "IV" | "TW");
        let wide = matches!(self.role.as_str(), "LM" | "RM" | "LV" | "RV");
        let mid = self.role.ends_with('M');
        let striker = self.role == "ST";
        let height = if tall { 179 } else { 166 } + (r.next() % if tall { 19 } else { 25 }) as u16;
        let weight = (height as f32 * 0.88 - 81. + r.unit() * 14.).round() as u16;
        let mut roll = |bias: f32| (self.skill + bias + 30. * (r.unit() - 0.5)).clamp(10., 97.);
        let strong = roll(9.);
        let weak = roll(-21.).min(strong - 2.);
        self.profile = Profile {
            height,
            weight,
            dribbling: roll(if wide || striker {
                7.
            } else if back {
                -8.
            } else {
                0.
            }),
            tackling: roll(if back {
                11.
            } else if striker {
                -14.
            } else {
                -3.
            }),
            passing: roll(if mid { 10. } else { 0. }),
            left_foot: if self.left { strong } else { weak },
            right_foot: if self.left { weak } else { strong },
            sprint: roll(if wide {
                9.
            } else if tall {
                -5.
            } else {
                1.
            }),
            endurance: roll(if mid || wide { 7. } else { 0. }),
            heading: roll(if striker || tall { 8. } else { -5. }),
            free_kick: roll(if mid { 1. } else { -14. }),
            penalty: roll(if striker { 7. } else { -6. }),
            corner: roll(if mid { 5. } else { -14. }),
            throw_in: roll(if wide { 8. } else { -9. }),
            ..self.profile.clone()
        };
    }
    pub fn overall(&self) -> f32 {
        let slot = ROLES[0].iter().position(|&r| r == self.role).unwrap_or(7);
        self.rating_at(0, slot, 100.) / (0.98 + self.dev.sharpness * 0.0004)
    }
    pub fn rating(&self, shape: usize, slot: usize) -> f32 {
        self.rating_at(shape, slot, self.fitness)
    }
    pub fn rating_at(&self, shape: usize, slot: usize, fitness: f32) -> f32 {
        let role = ROLES[shape][slot];
        let mismatch = if role == self.role {
            0.
        } else if role == "TW" || self.role == "TW" {
            40.
        } else if role.ends_with(self.role.chars().last().unwrap()) {
            4.
        } else {
            9.
        };
        let p = &self.profile;
        let attribute = match role {
            "TW" => p.save() * 0.68 + p.command * 0.17 + p.distribution * 0.15,
            "IV" => p.tackling * 0.53 + p.aerial() * 0.32 + p.passing * 0.15,
            "LV" | "RV" => {
                p.tackling * 0.4 + p.sprint * 0.25 + p.endurance * 0.2 + p.passing * 0.15
            }
            "ZM" => p.passing * 0.45 + p.endurance * 0.2 + p.tackling * 0.2 + p.dribbling * 0.15,
            "ST" => p.finishing * 0.45 + p.aerial() * 0.2 + p.touch * 0.15 + p.sprint * 0.2,
            _ => p.dribbling * 0.3 + p.sprint * 0.25 + p.passing * 0.2 + p.crossing * 0.25,
        };
        let foot = p.foot(shape, slot);
        let side = if role.starts_with(['L', 'R']) {
            0.16
        } else {
            0.05
        };
        ((0.78 * attribute + 0.12 * p.positioning + 0.10 * p.decision) * (1. - side) + foot * side
            - mismatch)
            .clamp(5., 99.)
            * (0.58 + fitness * 0.004 + self.dev.sharpness * 0.0004)
    }
}
impl Profile {
    pub fn save(&self) -> f32 {
        self.reflex * 0.42 + self.handling * 0.25 + self.positioning * 0.23 + self.composure * 0.10
    }
    pub fn action_foot(&self, y: f32) -> f32 {
        let left = (0.5 + (34. - y) / 52.).clamp(0.08, 0.92);
        left * self.left_foot + (1. - left) * self.right_foot
    }
    pub fn foot(&self, shape: usize, slot: usize) -> f32 {
        let role = ROLES[shape][slot];
        if role.starts_with('L') {
            return self.left_foot;
        }
        if role.starts_with('R') {
            return self.right_foot;
        }
        let y = crate::pitch::base(shape, slot, 0)[1];
        let left = if y < 34. {
            0.65
        } else if y > 34. {
            0.35
        } else {
            0.5
        };
        left * self.left_foot + (1. - left) * self.right_foot
    }
    // Small, bounded physical modifiers; the trained skill dominates a duel.
    pub fn aerial(&self) -> f32 {
        (self.heading * 0.72
            + self.jump * 0.28
            + ((self.height as f32 - 180.) * 0.45).clamp(-7., 7.)
            + self.contact() * 0.4)
            .clamp(1., 99.)
    }
    pub fn contact(&self) -> f32 {
        ((self.weight as f32 - 78.) * 0.16).clamp(-3., 3.)
            + (self.strength - 60.) * 0.12
            + (self.agility - 60.) * 0.04
    }
    pub fn fatigue(&self) -> f32 {
        (1. - (self.intermittent_speed() - 18.4) * (0.004 / 0.09)).clamp(0.8, 1.2)
    }
    pub fn develop(&mut self, drill: Drill, dose: f32, space: usize, pro: bool) {
        use Drill::*;
        let add = |score: &mut f32, weight: f32| {
            *score = (*score + (99. - *score).max(0.) * 0.0045 * dose * weight).min(99.);
        };
        // Fit remaining headroom per reference session to the measured six-week
        // changes. Pro and amateur sprint blocks have different repetition volumes.
        let adapt = |score: &mut f32, rate: f32| {
            *score += (99. - *score).max(0.) * (1. - (1. - rate).powf(dose));
        };
        match drill {
            Recovery => {}
            Technique => {
                add(&mut self.dribbling, 1.);
                add(&mut self.touch, 1.);
                add(&mut self.awareness, 0.7);
            }
            WeakFoot => {
                if self.left_foot < self.right_foot {
                    add(&mut self.left_foot, 1.4);
                } else {
                    add(&mut self.right_foot, 1.4);
                }
            }
            Passing => {
                add(&mut self.passing, 1.);
                add(&mut self.decision, 0.9);
                add(&mut self.awareness, 0.6);
            }
            Defence => {
                add(&mut self.tackling, 1.);
                add(&mut self.positioning, 1.);
                add(&mut self.anticipation, 0.8);
            }
            Finishing => {
                add(&mut self.heading, 0.7);
                add(&mut self.finishing, 1.);
                add(&mut self.composure, 0.6);
            }
            Endurance => {
                adapt(&mut self.endurance, 0.034);
                add(&mut self.repeat, 0.4);
            }
            Sprint => {
                let rate = if pro { 0.0369 } else { 0.0128 };
                adapt(&mut self.sprint, rate);
                adapt(&mut self.acceleration, 0.8 * rate);
                add(&mut self.repeat, 1.);
            }
            Strength => {
                add(&mut self.strength, 1.);
                add(&mut self.jump, 1.);
                add(&mut self.acceleration, 0.5);
            }
            Keeper => {
                add(&mut self.reflex, 1.);
                add(&mut self.command, 0.9);
                add(&mut self.handling, 1.);
                add(&mut self.distribution, 0.8);
                add(&mut self.positioning, 0.5);
            }
            Transition => {
                add(&mut self.anticipation, 1.);
                add(&mut self.crossing, 1.);
                add(&mut self.positioning, 0.7);
            }
            SetPieces => {
                add(&mut self.free_kick, 1.);
                add(&mut self.penalty, 1.);
                add(&mut self.corner, 1.);
                add(&mut self.throw_in, 1.);
            }
        }
        if matches!(drill, Passing | Transition | Defence) {
            match space {
                0 => {
                    add(&mut self.agility, 0.9);
                    add(&mut self.touch, 0.7);
                }
                1 => {
                    add(&mut self.agility, 0.5);
                    add(&mut self.endurance, 0.5);
                }
                _ => {
                    add(&mut self.sprint, 0.6);
                    add(&mut self.repeat, 0.7);
                }
            }
        }
    }
}
