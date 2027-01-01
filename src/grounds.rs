//! Buildings of a club: what they do, what they cost and how long they take.
use crate::{
    club::round_sum,
    model::{Game, Team},
    week::News,
    world::TIERS,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Facility {
    Stadium,
    Academy,
    Training,
    Medical,
    Scouting,
}
use Facility::*;
pub const FACILITIES: [Facility; 5] = [Stadium, Academy, Training, Medical, Scouting];
/// Highest level of every building.
pub const TOP: u8 = 4;
/// Places in the five stages of the stadium.
pub const CAPACITY: [i32; 5] = [500, 1_800, 6_500, 28_000, 62_000];
const STADIUM: [f32; 4] = [28e3, 250e3, 6e6, 45e6];
const HOUSE: [f32; 4] = [6e3, 45e3, 0.6e6, 9e6];
/// What a promoted club receives from the association and new sponsors.
const WELCOME: [i32; TIERS] = [0, 5_000, 25_000, 220_000, 4_500_000, 22_000_000];

/// Work in progress. A club builds one thing at a time.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Site {
    pub what: Facility,
    pub weeks: u8,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Grounds {
    pub levels: [u8; 5],
    pub site: Option<Site>,
}
/// Usual level in a division.
pub fn standard(tier: usize, what: Facility) -> u8 {
    match what {
        Stadium => [0, 0, 1, 2, 3, 4][tier.min(5)],
        _ => [0, 1, 1, 2, 3, 4][tier.min(5)],
    }
}
/// Full price of a building at this level.
fn value(what: Facility, level: u8) -> f32 {
    let i = usize::from(level.clamp(1, TOP)) - 1;
    match what {
        Stadium => STADIUM[i],
        Academy => HOUSE[i],
        Training => HOUSE[i] * 1.2,
        Medical => HOUSE[i] * 0.6,
        Scouting => HOUSE[i] * 0.5,
    }
}
pub fn price(what: Facility, level: u8) -> i32 {
    round_sum(value(what, level))
}
pub fn weeks(what: Facility, level: u8) -> u8 {
    let i = usize::from(level.clamp(1, TOP)) - 1;
    if what == Stadium {
        [8, 14, 22, 32][i]
    } else {
        [5, 8, 12, 18][i]
    }
}
/// Staff, energy and repairs per week.
pub fn upkeep(what: Facility, level: u8) -> f32 {
    if level == 0 {
        return 0.;
    }
    value(what, level) * if what == Stadium { 0.02 } else { 0.06 } / 34.
}
impl Facility {
    pub fn name(self) -> &'static str {
        tr!([
            "facility.stadium",
            "facility.academy",
            "facility.training",
            "facility.medical",
            "facility.scouting",
        ][self as usize])
    }
    /// What this level does, in one short line.
    pub fn effect(self, level: u8, tier: usize) -> String {
        let signed = |v: f32, digits| crate::text::signed(v, digits);
        let mut g = Grounds::default();
        g.levels[self as usize] = level;
        match self {
            Stadium => tr!(
                "facility.stadium_effect",
                n = crate::text::whole(i64::from(CAPACITY[usize::from(level.min(TOP))]))
            ),
            Academy => tr!(
                "facility.academy_effect",
                n = Grounds::youngsters(level),
                more = signed(g.talent(tier), 1)
            ),
            Training => tr!("facility.training_effect", n = 8 * u32::from(level)),
            Medical => tr!(
                "facility.medical_effect",
                n = signed((Grounds::care(level) - 1.) * 100., 0)
            ),
            Scouting => tr!(
                "facility.scouting_effect",
                n = 13 + Grounds::network(level),
                sure = 10 * u32::from(level)
            ),
        }
    }
}
impl Grounds {
    pub fn usual(tier: usize) -> Self {
        Self {
            levels: FACILITIES.map(|f| standard(tier, f)),
            site: None,
        }
    }
    pub fn level(&self, what: Facility) -> u8 {
        self.levels[what as usize]
    }
    fn above(&self, what: Facility, tier: usize) -> f32 {
        f32::from(self.level(what)) - f32::from(standard(tier, what))
    }
    /// Clubs led by the computer keep up with their division, one step each summer.
    pub(crate) fn follow(&mut self, tier: usize) {
        for f in FACILITIES {
            let l = &mut self.levels[f as usize];
            *l = (*l + 1).min(standard(tier, f).max(*l));
        }
    }
    /// Places that can be used at the moment.
    pub fn capacity(&self) -> i32 {
        let places = CAPACITY[usize::from(self.level(Stadium)).min(4)];
        if self.site.is_some_and(|s| s.what == Stadium) {
            places * 4 / 5
        } else {
            places
        }
    }
    /// Running costs compared with an ordinary club of the division.
    pub fn extra_upkeep(&self, tier: usize) -> i32 {
        FACILITIES
            .iter()
            .map(|&f| upkeep(f, self.level(f)) - upkeep(f, standard(tier, f)))
            .sum::<f32>() as i32
    }
    /// Young players who join every summer.
    pub fn youngsters(level: u8) -> usize {
        2 + usize::from(level).div_ceil(2)
    }
    /// How much more talented they are than elsewhere in the division.
    pub fn talent(&self, tier: usize) -> f32 {
        (1.5 * self.above(Academy, tier)).clamp(-3., 4.5)
    }
    /// Progress in training.
    pub fn coaching(level: u8) -> f32 {
        1. + 0.08 * f32::from(level)
    }
    /// Frequency and length of injuries.
    pub fn care(level: u8) -> f32 {
        1.14 - 0.09 * f32::from(level)
    }
    /// Additional names on the list of candidates.
    pub fn network(level: u8) -> usize {
        usize::from(level)
    }
    /// How well the staff know a candidate from the start.
    pub fn insight(level: u8) -> f32 {
        0.1 * f32::from(level)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Permit {
    Ready,
    Busy,
    Finished,
    Poor,
}
impl Team {
    pub fn permit(&self, what: Facility) -> Permit {
        let level = self.grounds.level(what);
        if level >= TOP {
            Permit::Finished
        } else if self.grounds.site.is_some() {
            Permit::Busy
        } else if self.money < price(what, level + 1) {
            Permit::Poor
        } else {
            Permit::Ready
        }
    }
}
impl Game {
    /// Start to build the next level. The price is due at once.
    pub fn build(&mut self, what: Facility) -> bool {
        if self.club().permit(what) != Permit::Ready {
            return false;
        }
        let level = self.club().grounds.level(what) + 1;
        self.pay(-price(what, level), |b| &mut b.building);
        self.teams[self.manager].grounds.site = Some(Site {
            what,
            weeks: weeks(what, level),
        });
        self.refresh_live();
        true
    }
    /// One more week on the building site.
    pub(crate) fn building_week(&mut self) {
        let grounds = &mut self.teams[self.manager].grounds;
        let Some(site) = &mut grounds.site else {
            return;
        };
        site.weeks = site.weeks.saturating_sub(1);
        if site.weeks == 0 {
            let what = site.what;
            grounds.site = None;
            grounds.levels[what as usize] = (grounds.levels[what as usize] + 1).min(TOP);
            let level = grounds.level(what);
            self.tell(News::Built { what, level });
        }
    }
    /// What the assistant would build next, if the club can afford it without trouble.
    pub(crate) fn suggestion(&self) -> Option<Facility> {
        let t = self.club();
        let reserve = crate::club::reserve(t.tier, t.wealth);
        let tight = t.draw() > t.grounds.capacity() as f32 * 0.92;
        FACILITIES
            .into_iter()
            .filter(|&f| {
                t.permit(f) == Permit::Ready
                    && t.money - price(f, t.grounds.level(f) + 1) > reserve / 4
                    && t.grounds.level(f) < standard(t.tier, f) + 1
                    && (f != Stadium || tight)
            })
            .min_by_key(|&f| {
                let behind = i32::from(standard(t.tier, f)) - i32::from(t.grounds.level(f));
                (-behind, f != Stadium, price(f, t.grounds.level(f) + 1))
            })
    }
    /// A promoted club gets help to meet the conditions of its new division.
    pub(crate) fn welcome(&mut self, tier: usize) {
        self.pay(WELCOME[tier.min(TIERS - 1)], |b| &mut b.prizes);
    }
}
/// How a match looks: the host's stadium in the light of the season.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Light {
    Summer,
    Autumn,
    Snow,
    Night,
}
impl Light {
    pub fn file(self) -> &'static str {
        ["summer", "autumn", "snow", "night"][self as usize]
    }
}
impl Game {
    /// Season of the year, without the time of day.
    pub fn weather(&self) -> Light {
        let chance = (self.start.seed as usize)
            .wrapping_mul(31)
            .wrapping_add(self.year * 17 + self.day * 43)
            % 10;
        match self.day {
            0..=8 | 26.. => Light::Summer,
            15..=21 if chance < 6 => Light::Snow,
            _ => Light::Autumn,
        }
    }
    pub fn scenery(&self) -> (u8, Light) {
        let stage = self.teams[self.live.ids[0]].grounds.level(Stadium).min(4);
        // Village grounds have no floodlights, so their cup ties start in the afternoon.
        let light = if self.midweek && stage > 0 {
            Light::Night
        } else {
            self.weather()
        };
        (stage, light)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::longrun::autopilot;

    #[test]
    fn buildings_take_time_and_change_the_club() {
        let mut g = Game::new();
        assert_eq!(g.club().grounds.levels, [0; 5]);
        assert!(g.scenery().0 == 0);
        g.teams[g.manager].money = 90_000;
        assert!(g.build(Stadium));
        assert!(!g.build(Academy), "one site at a time");
        assert_eq!(g.club().money, 90_000 - price(Stadium, 1));
        assert!(g.club().grounds.capacity() < CAPACITY[0]);
        let mut played = 0;
        while g.club().grounds.site.is_some() {
            g.board.trust = 90.;
            autopilot(&mut g);
            played += 1;
        }
        assert!(played >= usize::from(weeks(Stadium, 1)));
        assert_eq!(g.club().grounds.capacity(), CAPACITY[1]);
        assert!(g.club().weekly_running() > 0);
    }
    #[test]
    fn expanding_too_early_hurts() {
        let mut g = Game::new();
        let before = g.club().wage_budget();
        g.teams[g.manager].grounds.levels = [1; 5];
        let modest = g.club().wage_budget();
        g.teams[g.manager].grounds.levels = [1, 2, 2, 2, 2];
        let proud = g.club().wage_budget();
        assert!(modest > before * 2 / 3, "{before} {modest}");
        assert!(proud < before / 3, "{before} {proud}");
    }
    #[test]
    fn crowds_fit_into_every_stadium() {
        let mut g = Game::new();
        for _ in 0..8 {
            assert!(g.live.crowd <= g.teams[g.live.ids[0]].grounds.capacity());
            g.board.trust = 90.;
            autopilot(&mut g);
        }
        for tier in 0..TIERS {
            let usual = crate::world::usual_crowd(tier);
            let places = Grounds::usual(tier).capacity() as f32;
            assert!(usual * 1.3 < places, "{tier}: {usual} in {places}");
        }
    }
}
