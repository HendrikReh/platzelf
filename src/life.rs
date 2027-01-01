//! Players as people: talent, growth, ageing, character, mood and injuries.
//! Every number that describes a career over the years lives here.
use crate::{
    model::{Player, Rng, Role},
    profile::Profile,
    world::{TIERS, tier_level},
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Trait {
    Leader,
    BigGame,
    Hothead,
    Tough,
    Fragile,
    Diligent,
    Casual,
    Loyal,
    Ambitious,
    LateBloomer,
    Joker,
    Cheerful,
}
use Trait::*;
pub const TRAITS: [Trait; 12] = [
    Leader,
    BigGame,
    Hothead,
    Tough,
    Fragile,
    Diligent,
    Casual,
    Loyal,
    Ambitious,
    LateBloomer,
    Joker,
    Cheerful,
];
impl Trait {
    pub fn name(self) -> &'static str {
        tr!([
            "trait.leader",
            "trait.big_game",
            "trait.hothead",
            "trait.tough",
            "trait.fragile",
            "trait.diligent",
            "trait.casual",
            "trait.loyal",
            "trait.ambitious",
            "trait.late_bloomer",
            "trait.joker",
            "trait.cheerful",
        ][self as usize])
    }
    pub fn effect(self) -> &'static str {
        tr!([
            "trait.leader_effect",
            "trait.big_game_effect",
            "trait.hothead_effect",
            "trait.tough_effect",
            "trait.fragile_effect",
            "trait.diligent_effect",
            "trait.casual_effect",
            "trait.loyal_effect",
            "trait.ambitious_effect",
            "trait.late_bloomer_effect",
            "trait.joker_effect",
            "trait.cheerful_effect",
        ][self as usize])
    }
    pub(crate) fn against(self, other: Self) -> bool {
        self == other
            || matches!(
                (self, other),
                (Tough, Fragile)
                    | (Fragile, Tough)
                    | (Diligent, Casual)
                    | (Casual, Diligent)
                    | (Loyal, Ambitious)
                    | (Ambitious, Loyal)
                    | (Hothead, Cheerful)
                    | (Cheerful, Hothead)
            )
    }
    fn draw(r: &mut Rng) -> Vec<Trait> {
        let first = TRAITS[r.pick(TRAITS.len())];
        let second = TRAITS[r.pick(TRAITS.len())];
        if r.unit() < 0.45 && !first.against(second) {
            vec![first, second]
        } else {
            vec![first]
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Harm {
    Bruise,
    Strain,
    Ankle,
    Muscle,
    Fracture,
    Ligament,
    /// Not hurt at all, just somewhere else.
    Away,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Injury {
    pub harm: Harm,
    pub weeks: u8,
    /// The manager has read about it.
    pub told: bool,
}
impl Injury {
    pub fn new(harm: Harm, weeks: u8) -> Self {
        Self {
            harm,
            weeks,
            told: false,
        }
    }
    pub fn draw(r: &mut Rng) -> Self {
        let (harm, low, high) = match r.unit() {
            v if v < 0.30 => (Harm::Bruise, 1, 1),
            v if v < 0.58 => (Harm::Strain, 1, 3),
            v if v < 0.80 => (Harm::Ankle, 2, 4),
            v if v < 0.945 => (Harm::Muscle, 3, 6),
            v if v < 0.985 => (Harm::Fracture, 8, 13),
            _ => (Harm::Ligament, 20, 30),
        };
        Self::new(harm, low + r.pick(usize::from(high - low) + 1) as u8)
    }
    /// Good medical care shortens the break.
    pub fn treated(mut self, care: f32) -> Self {
        self.weeks = ((f32::from(self.weeks) * care).round() as u8).max(1);
        self
    }
    pub fn name(self) -> &'static str {
        tr!([
            "injury.bruise",
            "injury.strain",
            "injury.ankle",
            "injury.muscle",
            "injury.fracture",
            "injury.ligament",
            "injury.away",
        ][self.harm as usize])
    }
}
/// One finished season of a career.
#[derive(Clone, Serialize, Deserialize)]
pub struct Season {
    pub year: usize,
    pub club: usize,
    pub tier: u8,
    pub games: u16,
    pub goals: u16,
    pub rating: f32,
}

/// Somebody who left a lasting mark on the managed club.
#[derive(Clone, Serialize, Deserialize)]
pub struct Alumnus {
    pub id: u32,
    pub name: String,
    pub role: Role,
    pub face: u32,
    pub nation: usize,
    pub traits: Vec<Trait>,
    pub games: u32,
    pub goals: u32,
    pub club: usize,
    pub since: usize,
    pub until: usize,
    pub retired: Option<usize>,
    pub homegrown: bool,
    /// Number as a coach, for those who stay in football.
    pub coach: Option<u32>,
    /// Playing overseas, and the year in which that will end.
    pub overseas: Option<usize>,
}
impl Player {
    /// Matches and goals for one club, including the running season.
    pub fn at_club(&self, club: usize, current: bool) -> (u32, u32) {
        let now = if current {
            (u32::from(self.games), u32::from(self.goals))
        } else {
            (0, 0)
        };
        self.seasons
            .iter()
            .filter(|s| s.club == club)
            .fold(now, |(a, b), s| {
                (a + u32::from(s.games), b + u32::from(s.goals))
            })
    }
    /// Create a person whose overall rating matches `level` exactly.
    pub fn create(
        r: &mut Rng,
        country: usize,
        role: Role,
        age: u8,
        level: f32,
        potential: f32,
    ) -> Self {
        let names = crate::text::names();
        let origin = if country > 0 && r.unit() < 0.12 || country == 0 && r.unit() < 0.05 {
            r.pick(6)
        } else {
            country
        };
        let mut p = Player {
            first: names.first[origin][r.pick(names.first[origin].len())].clone(),
            name: names.last[origin][r.pick(names.last[origin].len())].clone(),
            role,
            left: role.left() || (!role.right() && r.unit() < 0.3),
            age,
            nation: origin,
            face: r.next(),
            potential,
            bias: r.normal().clamp(-2., 2.) * 0.5,
            traits: Trait::draw(r),
            morale: 55. + r.unit() * 20.,
            fitness: 89. + 11. * r.unit(),
            ..Default::default()
        };
        p.profile = Profile::draw(r, role, p.left, level - 4.);
        // Youngsters are quick but raw, veterans read the game.
        let years = f32::from(age);
        let mind = ((years - 25.) * 0.9).clamp(-7., 6.);
        let legs = ((26. - years) * 0.5).clamp(-9., 3.);
        for v in p.profile.mental() {
            *v = (*v + mind).clamp(5., 98.);
        }
        for v in p.profile.physical() {
            *v = (*v + legs).clamp(8., 98.);
        }
        p.shift_to(level);
        p
    }
    pub fn shift_to(&mut self, level: f32) {
        for _ in 0..4 {
            let step = level - self.overall();
            for v in self.profile.trainable() {
                *v = (*v + step).clamp(5., 99.);
            }
        }
    }
    pub fn is(&self, t: Trait) -> bool {
        self.traits.contains(&t)
    }
    pub fn available(&self) -> bool {
        self.ban == 0 && self.injury.is_none()
    }
    pub fn full_name(&self) -> String {
        format!("{} {}", self.first, self.name)
    }
    /// Keepers mature and decline about four years later.
    fn clock(&self) -> f32 {
        f32::from(self.age)
            - if self.role == Role::Keeper { 4. } else { 0. }
            - if self.is(LateBloomer) { 2. } else { 0. }
    }
    /// How strongly training and match time work at this age.
    pub fn learning(&self) -> f32 {
        let base = match self.clock() {
            v if v < 19. => 1.25,
            v if v < 22. => 1.15,
            v if v < 25. => 0.85,
            v if v < 28. => 0.5,
            v if v < 31. => 0.25,
            _ => 0.12,
        };
        base * if self.is(Diligent) {
            1.2
        } else if self.is(Casual) {
            0.8
        } else {
            1.
        }
    }
    /// Head room below the personal ceiling. A little fine-tuning is always possible.
    pub fn room(&self) -> f32 {
        ((self.potential - self.overall()) / 8.).clamp(0.05, 1.2) * self.learning()
    }
    /// One ordinary week outside the training plan: maturing, match experience and ageing.
    /// A midweek match splits the week into two parts of `days`.
    pub fn live_week(&mut self, minutes: f32, days: usize) {
        let part = days as f32 / 7.;
        let clock = self.clock();
        let gap = self.potential - self.overall();
        if gap > 0. && clock < 29. {
            let season = match clock {
                v if v < 19. => 0.17,
                v if v < 23. => 0.21,
                v if v < 26. => 0.15,
                _ => 0.07,
            };
            let pace = self.learning() / 1.0_f32.max(season * 4.);
            let step =
                part * gap * season / 34. * (0.55 + 0.8 * minutes / 90.) * pace.clamp(0.7, 1.3);
            for v in self.profile.trainable() {
                *v = (*v + step).min(99.);
            }
        }
        let wear = if self.is(Diligent) { 0.8 } else { 1. };
        if clock > 28.5 {
            let loss = part * 0.75 * (clock - 28.).powf(1.2) / 34. * wear;
            for v in self.profile.physical() {
                *v = (*v - loss).max(8.);
            }
        }
        if clock > 31.5 {
            let loss = part * 0.55 * (clock - 31.) / 34. * wear;
            for v in self.profile.technical() {
                *v = (*v - loss).max(8.);
            }
        }
        // Experience keeps growing until the early thirties, above all by playing.
        if clock < 32. {
            let gain = (0.45 + 0.75 * minutes / 90.) * part / 34.;
            for v in self.profile.mental() {
                *v += (97. - *v).max(0.) / 28. * gain;
            }
            self.profile.composure += (97. - self.profile.composure).max(0.) / 28. * gain * 0.7;
        }
        // Stamina has to be worked for.
        self.profile.endurance = (self.profile.endurance - 0.8 * part / 34.).max(8.);
        self.profile.repeat = (self.profile.repeat - 0.5 * part / 34.).max(8.);
        self.known = (self.known + 0.006 * part + 0.008 * minutes / 90.).min(1.);
        self.share += (minutes / 90. - self.share) * 0.14 * part;
        let expected = [0.1, 0.28, 0.55][usize::from(self.promise.min(2))];
        self.morale += (60. - self.morale) * 0.04 * part;
        if self.injury.is_none() {
            let lack =
                (expected - self.share).max(0.) * [2., 2.5, 3.][usize::from(self.promise.min(2))];
            self.morale += (self.share * 0.9 - lack) * part;
        }
        if self.is(Cheerful) {
            self.morale = self.morale.max(45.);
        }
        self.morale = self.morale.clamp(5., 100.);
        if days >= 4
            && let Some(injury) = &mut self.injury
        {
            injury.weeks = injury.weeks.saturating_sub(1);
            if injury.weeks == 0 {
                self.back = injury.harm != Harm::Away;
                self.injury = None;
            }
        }
    }
    /// Chance to stop playing at the end of this season.
    pub fn retiring(&self) -> f32 {
        let age = self.age - if self.role == Role::Keeper { 3 } else { 0 };
        match age {
            0..=31 => 0.,
            32 => 0.05,
            33 => 0.18,
            34 => 0.34,
            35 => 0.55,
            36 => 0.78,
            _ => 1.,
        }
    }
    /// Lower and upper end of what the staff believe is possible.
    pub fn estimate(&self) -> (f32, f32) {
        let width = 1. + 9. * (1. - self.known);
        let mid = self.potential.max(self.overall()) + self.bias * width * 0.6;
        let low = (mid - width).max(self.overall() - 1.);
        (low, (mid + width).max(low + 1.))
    }
    /// "Landesliga to 2. Liga": the estimate in words that mean something.
    pub fn outlook(&self) -> String {
        let (low, high) = self.estimate();
        let name = |v: f32| {
            let tier = (0..TIERS)
                .min_by_key(|&t| ((tier_level(t) - v).abs() * 100.) as i32)
                .unwrap();
            crate::text::names().tiers[tier].as_str()
        };
        let (a, b) = (name(low), name(high));
        if a == b {
            a.into()
        } else {
            tr!("player.outlook", low = a, high = b)
        }
    }
    /// Small factor on everything a player does in a match.
    pub fn mood(&self) -> f32 {
        0.982 + self.morale * 0.0003
    }
    pub fn cheer(&mut self, change: f32) {
        self.morale = (self.morale + change).clamp(5., 100.);
    }
    /// Weekly risk from tired legs, on top of knocks picked up in matches.
    pub fn strain_risk(&self, minutes: f32) -> f32 {
        let tired = (self.dev.residual / 14.).min(2.) + (68. - self.fitness).max(0.) / 25.;
        0.0035
            * (0.35 + minutes / 90.)
            * (1. + tired)
            * (1. + (f32::from(self.age) - 30.).max(0.) * 0.08)
            * if self.is(Fragile) {
                1.9
            } else if self.is(Tough) {
                0.55
            } else {
                1.
            }
    }
    pub fn birthday(&mut self, year: usize, club: usize, tier: usize) {
        if self.games > 0 {
            self.seasons.push(Season {
                year,
                club,
                tier: tier as u8,
                games: self.games,
                goals: self.goals,
                rating: self.overall(),
            });
        }
        self.age += 1;
        self.goals = 0;
        self.euro_goals = 0;
        self.yellow = 0;
        self.red = 0;
        self.ban = 0;
        self.other_yellow = 0;
        self.other_red = 0;
        self.other_ban = 0;
        self.games = 0;
        self.fitness = 100.;
        self.dev.residual = 0.;
        self.dev.sharpness *= 0.6;
        if let Some(injury) = &mut self.injury {
            injury.weeks = injury.weeks.saturating_sub(8);
            if injury.weeks == 0 {
                self.injury = None;
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn follow(role: Role, seed: u64, traits: Vec<Trait>) -> Vec<(u8, f32, f32, f32)> {
        let mut r = Rng(seed);
        let mut p = Player::create(&mut r, 0, role, 17, 58., 76.);
        p.traits = traits;
        let mut rows = vec![];
        while p.age < 39 {
            for _ in 0..34 {
                p.live_week(70., 7);
            }
            rows.push((p.age, p.overall(), p.profile.sprint, p.profile.decision));
            p.birthday(2026, 0, 0);
        }
        rows
    }
    #[test]
    fn careers_rise_peak_and_fade_with_speed_first() {
        for seed in 0..40 {
            let rows = follow(Role::Striker, seed * 7919 + 1, vec![Leader]);
            let at = |age: u8| rows.iter().find(|r| r.0 == age).unwrap();
            let best = rows.iter().max_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
            assert!((24..=31).contains(&best.0), "peak at {}", best.0);
            assert!(at(23).1 > 70. && best.1 < 78., "{} {}", at(23).1, best.1);
            assert!(at(35).1 < best.1 - 3., "{} {}", at(35).1, best.1);
            assert!(at(33).2 < at(27).2 - 4., "speed fades");
            assert!(at(33).3 >= at(27).3, "decisions do not");
        }
        let keeper = follow(Role::Keeper, 5, vec![Leader]);
        let best = keeper.iter().max_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
        assert!(best.0 >= 28, "keepers peak later, here {}", best.0);
    }
    #[test]
    fn estimates_narrow_with_knowledge() {
        let mut r = Rng(9);
        let mut p = Player::create(&mut r, 0, Role::CentreMid, 18, 60., 78.);
        let (low, high) = p.estimate();
        p.known = 1.;
        let (sure_low, sure_high) = p.estimate();
        assert!(sure_high - sure_low < (high - low) * 0.4);
        assert!(sure_low <= p.potential + 1. && sure_high >= p.potential - 1.);
        assert!(!p.outlook().is_empty());
    }
    #[test]
    fn most_injuries_are_short() {
        let mut r = Rng(4);
        let weeks: Vec<_> = (0..4000).map(|_| Injury::draw(&mut r).weeks).collect();
        let share = |f: fn(u8) -> bool| weeks.iter().filter(|&&w| f(w)).count() as f32 / 4000.;
        assert!(share(|w| w <= 4) > 0.8);
        assert!((0.005..0.04).contains(&share(|w| w >= 20)));
    }
}
