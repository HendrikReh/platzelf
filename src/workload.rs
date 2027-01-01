//! External running load and perceived exertion. See docs/calibration.md for
//! the measurement protocols and extrapolations used for non-reference drills.
use crate::{profile::Profile, training::Drill};

// Days before the next fixture (1..5). Minutes, total m, m above 19 km/h, sRPE.
const PRO: [[f32; 4]; 5] = [
    [86.1, 3564.7, 72.4, 212.3],
    [73.2, 5404.7, 190.4, 274.3],
    [72.8, 6205.6, 219.7, 342.4],
    [74.2, 5943.9, 249.3, 334.4],
    [80.2, 7482., 274.8, 331.7],
];

// Small, medium and large spaces. Total distance, then 5.5–7 and >7 m/s combined.
// Columns are centre-back, full-back, central midfielder, wide midfielder, forward.
const AMATEUR: [[[f32; 5]; 2]; 3] = [
    [
        [5144.6, 5353.1, 5676.5, 5178.6, 5473.8],
        [66.9, 126.6, 121.6, 100.8, 140.3],
    ],
    [
        [4832.6, 5286.8, 5460.8, 5235.5, 5204.8],
        [199.8, 347.6, 323.8, 322.1, 378.1],
    ],
    [
        [5905.9, 6214.2, 6902., 6236.9, 6466.],
        [123.3, 292., 249.6, 251.8, 324.1],
    ],
];

pub struct Session {
    pub pro: bool,
    pub days_to_match: usize,
    pub minutes: f32,
    pub intensity: f32,
    pub space: usize,
    pub drill: Drill,
}
#[derive(Default)]
pub struct Load {
    pub meters: f32,
    pub fast: f32,
    pub srpe: f32,
    pub sprint_dose: f32,
    pub peak_set: f32,
}
impl Session {
    pub fn estimate(&self, role: crate::model::Role, profile: &Profile) -> Load {
        use Drill::*;
        if self.drill == Recovery {
            return Load::default();
        }
        let [time, total, fast, internal] = PRO[self.days_to_match.clamp(1, 5) - 1];
        let scale = self.minutes * self.intensity;
        let space = self.space.min(2);
        let (distance_rate, fast_rate) = if self.pro {
            (
                total / time * [0.88, 1., 1.1][space],
                fast / time * [0.56, 1., 1.4][space],
            )
        } else {
            let i = crate::movement::position(role);
            let d = [100., 98., 94.][space];
            (AMATEUR[space][0][i] / d, AMATEUR[space][1][i] / d)
        };
        // Non-running exercises and keeper-specific sessions have no comparable GPS sample.
        let (volume, effort) = match self.drill {
            Keeper => (0.35, 0.8),
            Strength => (0.2, 1.1),
            WeakFoot | SetPieces | Technique => (0.8, 0.75),
            Endurance => (1.2, 1.2),
            Sprint => (0.85, 1.15),
            _ => (1., 1.),
        };
        let mut load = Load {
            meters: distance_rate * scale * volume,
            fast: fast_rate * scale * volume,
            srpe: (internal / time * scale * effort).min(10. * self.minutes),
            ..Default::default()
        };
        if self.drill == Sprint {
            // Simulated full-rest straight runs. At standard intensity, one pro
            // block is 4 × 25 m in 5 minutes, one amateur session is 3 × 6 × 30 m.
            let (length, reps, minutes) = if self.pro {
                (25., 4., 60.)
            } else {
                (30., 18., 90.)
            };
            let runs = (reps * scale / minutes).round();
            let (event, high) =
                profile.sprint_distances(length, if self.pro { 19. / 3.6 } else { 5.5 });
            load.sprint_dose = runs / reps;
            load.fast = load.fast.max(high * runs);
            if self.pro {
                load.peak_set = event * runs.min(4.);
            }
        }
        load
    }
}
