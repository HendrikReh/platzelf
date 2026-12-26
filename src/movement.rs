//! One-second movement model. Effort is a gameplay estimate, in arbitrary units.
use crate::{
    pitch::{Point, Stat},
    profile::Profile,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Motion {
    pub speed: f32,
    pub burst: f32,
    pub sprints: u16,
    #[serde(default)]
    pub sprint_m: f32,
    #[serde(default)]
    pub above24: f32,
    pub fast_m: f32,
    pub starts: u16,
    pub stops: u16,
    pub load: f32,
    pub peak: f32,
    pub sprinting: bool,
}
impl Stat {
    pub fn advance(&mut self, pos: &mut Point, goal: Point, desired: f32, p: &Profile) -> bool {
        let d = crate::pitch::distance(*pos, goal);
        let m = &mut self.motion;
        let capacity = p.running_capacity(self.fit) * (1. - m.burst * 0.23);
        let limit = desired.min(p.speed_limit()) * capacity;
        let accel = p.speed_gain() * capacity;
        let brake = 1.8 + p.agility * 0.026;
        let speed = limit
            .min((2. * brake * d).sqrt())
            .clamp((m.speed - brake).max(0.), m.speed + accel)
            .min(d);
        let change = speed - m.speed;
        let sprint = speed >= 7.;
        let start = sprint && !m.sprinting;
        m.sprints += u16::from(start);
        m.sprinting = sprint;
        if speed > 24. / 3.6 {
            m.above24 += speed;
        }
        if sprint {
            m.sprint_m += speed;
        }
        if speed >= 5.5 {
            m.fast_m += speed;
        }
        m.starts += u16::from(change > 2.);
        m.stops += u16::from(change < -2.);
        let cost =
            speed * (1. + (speed - 3.5).max(0.) * 0.24) + (change.abs() - 1.4).max(0.) * 0.65;
        m.burst = (m.burst + (speed - 4.).max(0.) * 0.029 - (1. + p.repeat * 0.015) * 0.008)
            .clamp(0., 1.);
        m.load += cost;
        m.speed = speed;
        m.peak = m.peak.max(speed);
        self.meters += speed;
        self.seconds += 1;
        self.fit = (self.fit - cost * p.fatigue() * 0.00225).max(15.);
        if speed == d {
            *pos = goal;
        } else {
            for k in 0..2 {
                pos[k] += (goal[k] - pos[k]) * speed / d;
            }
        }
        start
    }
}

// Movement choices rather than quotas: defenders still have to react to play,
// and players can only hit the requested speed if they have time and space.
// Columns are support speed in m/s, fast-run and maximal-run windows in %.
// Rows are centre-backs, full-backs, central and wide midfielders, strikers.
const REGIONAL: [[f32; 3]; 5] = [
    [1.54, 26., 7.],
    [1.64, 85., 21.],
    [1.86, 60., 11.],
    [1.64, 57., 13.],
    [1.69, 69., 20.],
];
const DOMESTIC: [[f32; 3]; 5] = [
    [1.72, 49., 11.],
    [1.90, 64., 21.],
    [2.05, 55., 15.],
    [1.89, 67., 23.],
    [1.68, 60., 19.],
];
const CONTINENTAL: [[f32; 3]; 5] = [
    [1.82, 41., 7.],
    [2.00, 61., 15.],
    [2.23, 52., 7.],
    [1.91, 65., 11.],
    [1.61, 52., 8.],
];
pub fn movement_plan(role: &str, pro: bool, upper: bool, europe: bool) -> [f32; 3] {
    if role == "TW" {
        return [1.68, 0., 0.];
    }
    let i = position(role);
    if europe {
        CONTINENTAL[i]
    } else if pro {
        DOMESTIC[i]
    } else if upper {
        REGIONAL[i]
    } else {
        [1.08, 21., if i == 1 || i == 3 { 6. } else { 3. }]
    }
}
pub fn position(role: &str) -> usize {
    match role {
        "IV" => 0,
        "LV" | "RV" => 1,
        "ZM" => 2,
        "ST" => 4,
        "TW" => 0,
        _ => 3,
    }
}

impl Profile {
    fn running_capacity(&self, fit: f32) -> f32 {
        1. - (100. - fit) * 0.002
    }
    fn speed_limit(&self) -> f32 {
        5.2 + self.sprint * 0.04
    }
    fn speed_gain(&self) -> f32 {
        1.45 + self.acceleration * 0.026
    }
    /// Straight sprint from rest with a run-through finish. Same velocity
    /// increments and speed ceiling as the match, interpolate the last second.
    pub fn sprint_time(&self, meters: f32, fit: f32) -> f32 {
        self.straight_run(meters, fit, 5.5).0
    }
    pub fn sprint_distances(&self, meters: f32, threshold: f32) -> (f32, f32) {
        let (_, event, fast) = self.straight_run(meters, 100., threshold);
        (event, fast)
    }
    fn straight_run(&self, meters: f32, fit: f32, threshold: f32) -> (f32, f32, f32) {
        let mut left = meters;
        let (mut event, mut high, mut over4, mut over63) = (0., 0., 0., 0.);
        let mut v = 0_f32;
        let mut elapsed = 0.;
        let capacity = self.running_capacity(fit);
        loop {
            v = (v + self.speed_gain() * capacity).min(self.speed_limit() * capacity);
            let d = left.min(v);
            if v > 4. {
                event += d;
                over4 += d / v;
            }
            if v > 6.3 {
                over63 += d / v;
            }
            if v > threshold {
                high += d;
            }
            if left <= v {
                if over4 < 2. || over63 < 1. {
                    event = 0.;
                }
                return (elapsed + d / v, event, high);
            }
            left -= v;
            elapsed += 1.;
        }
    }
    pub fn intermittent_speed(&self) -> f32 {
        13. + 0.09 * self.endurance
    }
}
