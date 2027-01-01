//! Money and working conditions of the managed club.
use crate::{
    grounds::{Facility::Stadium, standard},
    model::{Game, Team},
    pitch::Match,
    world::{fair_price, usual_crowd},
};
use serde::{Deserialize, Serialize};

/// Sponsors and television per season by division.
const PARTNERS: [f32; 6] = [15e3, 31e3, 92e3, 1.05e6, 17.5e6, 76e6];
/// Pitch, travel, staff and administration per season.
const RUNNING: [f32; 6] = [11.5e3, 24e3, 74e3, 0.72e6, 11.5e6, 46e6];
const WAGES: [(f32, f32); 8] = [
    (45., 4.),
    (58., 15.),
    (63., 31.),
    (68., 95.),
    (73., 950.),
    (78., 15500.),
    (83., 62000.),
    (92., 260000.),
];

/// Income and spending of one season.
#[derive(Clone, Copy, Default, Serialize, Deserialize)]
pub struct Books {
    pub tickets: i32,
    pub partners: i32,
    pub prizes: i32,
    pub sales: i32,
    pub wages: i32,
    pub running: i32,
    pub signings: i32,
    pub building: i32,
    pub interest: i32,
    /// What the stories of the season have brought or cost.
    pub extras: i32,
}
impl Books {
    pub fn income(&self) -> i32 {
        self.tickets + self.partners + self.prizes + self.sales + self.extras.max(0)
    }
    pub fn spending(&self) -> i32 {
        self.wages + self.running + self.signings + self.building + self.interest
            - self.extras.min(0)
    }
}
pub fn round_sum(value: f32) -> i32 {
    let step = match value.abs() {
        v if v < 100. => 1.,
        v if v < 1000. => 10.,
        v if v < 20000. => 100.,
        v if v < 200000. => 1000.,
        v if v < 2e6 => 10000.,
        _ => 100000.,
    };
    ((value / step).round() * step) as i32
}
/// Money a club of this size usually has in the bank.
pub fn reserve(tier: usize, wealth: f32) -> i32 {
    let tier = tier.min(5);
    round_sum((PARTNERS[tier] * 1.5) * 0.3 * (1. + 0.4 * wealth))
}
/// Weekly pay a player of this strength can expect.
pub fn market_wage(rating: f32) -> i32 {
    let rating = rating.clamp(45., 92.);
    let i = WAGES
        .windows(2)
        .position(|w| rating <= w[1].0)
        .unwrap_or(WAGES.len() - 2);
    let [(x, a), (y, b)] = [WAGES[i], WAGES[i + 1]];
    let t = (rating - x) / (y - x);
    round_sum((a.ln() + (b.ln() - a.ln()) * t).exp()).max(2)
}
/// What clubs of a division pay. Ability counts, but nobody in a village earns a
/// professional's wage: who wants more has to move up.
pub fn local_wage(rating: f32, tier: usize) -> i32 {
    let level = crate::world::tier_level(tier);
    let usual = market_wage(level) as f32 * 0.86;
    // World-class players know that they are rare.
    let star = 0.09 * (rating.min(94.) - 84.).max(0.);
    round_sum(usual * (0.12 * (rating.clamp(45., 94.) - level) + star).exp()).max(2)
}
/// Transfer value in euros. Amateurs change clubs without a fee.
pub fn market_value(rating: f32, potential: f32, age: u8) -> i32 {
    let age = f32::from(age);
    let promise = ((potential - rating).max(0.) * 0.45 * ((27. - age) / 8.).clamp(0., 1.)).min(6.);
    let years = ((34. - age) / 8.).clamp(0.12, 1.);
    let value = market_wage(rating + promise) as f32 * 95. * years;
    if value < 20000. { 0 } else { round_sum(value) }
}
impl Team {
    /// What another club pays for a player. Amateurs only bring a training fee.
    pub fn asking(&self, p: &crate::model::Player) -> i32 {
        let value = market_value(p.overall(), p.potential, p.age);
        if self.pro {
            value
        } else {
            value.min(round_sum(PARTNERS[self.tier] * 0.5))
        }
    }
    pub fn weekly_wages(&self) -> i32 {
        self.players.iter().map(|p| p.wage).sum()
    }
    pub fn weekly_partners(&self) -> i32 {
        (PARTNERS[self.tier] / 34. * (0.5 * self.wealth).exp()) as i32
    }
    pub fn weekly_running(&self) -> i32 {
        // Bigger clubs of a division have more staff and a bigger house.
        (RUNNING[self.tier] / 34. * (0.3 * self.wealth).exp()) as i32
            + self.grounds.extra_upkeep(self.tier)
            + self.helpers.iter().map(|h| h.wage).sum::<i32>()
    }
    /// Spectators at a normal home match, before chance.
    pub fn draw(&self) -> f32 {
        let games = (self.wins + self.draws + self.losses).max(1) as f32;
        let form =
            ((self.points as f32 / games - 1.35) * (games / 8.).min(1.) * 0.14).clamp(-0.18, 0.22);
        let price = self.price as f32 / fair_price(self.tier) as f32;
        // A new stand makes people curious.
        let stand =
            f32::from(self.grounds.level(Stadium)) - f32::from(standard(self.tier, Stadium));
        let wish = usual_crowd(self.tier)
            * (1. + 0.16 * self.wealth + form + self.buzz)
            * (1. + 0.1 * stand.clamp(-1., 2.))
            * (1.45 - 0.45 * price * price.max(0.6)).max(0.1);
        wish.min(self.grounds.capacity() as f32)
    }
    /// Everyone on the books gets a usual contract. Used when a club changes hands.
    pub fn sign_all(&mut self, year: usize) {
        let tier = self.tier;
        for (i, p) in self.players.iter_mut().enumerate() {
            if p.wage == 0 {
                p.wage = local_wage(p.overall(), tier);
                p.until = year + 1 + (i * 7 + p.id as usize) % 3;
            }
        }
        // Everybody knows where he stands in the squad.
        let line = self.lineup();
        let mut order: Vec<usize> = (0..self.players.len()).collect();
        order.sort_by_key(|i| !line.contains(i));
        order[11..].sort_by(|&a, &b| {
            self.players[b]
                .overall()
                .total_cmp(&self.players[a].overall())
        });
        for (rank, i) in order.into_iter().enumerate() {
            self.players[i].promise = match rank {
                0..=10 => 2,
                11..=15 => 1,
                _ => 0,
            };
        }
    }
    /// What the club can spend on wages per week without losing money.
    pub fn wage_budget(&self) -> i32 {
        let games = crate::world::SIZES[self.tier] as f32 - 1.;
        let tickets = self.draw() * self.price as f32 * games / 34.;
        (tickets as i32 + self.weekly_partners() - self.weekly_running()).max(0)
    }
    pub fn loan(&self) -> (i32, i32) {
        let sum = round_sum(reserve(self.tier, 0.) as f32 * 0.6);
        (sum, round_sum(sum as f32 * 1.1 / 34.))
    }
}
impl Game {
    /// Take the bank's loan and return its sum.
    pub fn borrow(&mut self) -> i32 {
        let t = &mut self.teams[self.manager];
        let (sum, rate) = t.loan();
        t.money += sum;
        t.debt = rate * 34;
        t.rate = rate;
        sum
    }
    pub fn club(&self) -> &Team {
        &self.teams[self.manager]
    }
    pub(crate) fn pay(&mut self, amount: i32, field: fn(&mut Books) -> &mut i32) {
        let money = &mut self.teams[self.manager].money;
        *money = money.saturating_add(amount);
        *field(&mut self.books) += amount.abs();
    }
    pub(crate) fn book_match(&mut self, m: &Match, europe: bool) {
        if m.ids[0] == self.manager {
            self.pay(m.crowd.saturating_mul(m.ticket), |b| &mut b.tickets);
        }
        if europe {
            self.pay(1_100_000, |b| &mut b.prizes);
        }
    }
    /// Weekly money from sponsors. Success brings up to sixty per cent more.
    pub fn sponsors(&self) -> i32 {
        let usual = self.club().weekly_partners() as f32;
        (usual * self.start.level.budget() * (1. + 0.6 * self.glory / 100.)) as i32
    }
    /// What the club can spend on wages per week without losing money.
    pub fn affordable(&self) -> i32 {
        let t = self.club();
        // Half of what lies idle in the bank may be paid out over a season.
        let idle = t.money - reserve(t.tier, t.wealth) * 3 / 2;
        let usual = (t.wage_budget() + self.sponsors() - t.weekly_partners()).max(0);
        usual + (idle.max(0) / 68).min(usual * 2 / 5)
    }
    pub(crate) fn book_week(&mut self) {
        // What people talk about today is forgotten in two months.
        self.teams[self.manager].buzz *= 0.92;
        self.building_week();
        let t = self.club();
        let partners = self.sponsors();
        let (wages, running) = (t.weekly_wages(), t.weekly_running());
        self.pay(partners, |b| &mut b.partners);
        self.pay(-wages, |b| &mut b.wages);
        self.pay(-running, |b| &mut b.running);
        let t = &mut self.teams[self.manager];
        if t.debt > 0 {
            let rate = t.rate.min(t.debt);
            t.debt -= rate;
            self.pay(-rate, |b| &mut b.interest);
        }
        if self.club().money < 0 {
            let interest = (self.club().money as f32 * 0.002) as i32;
            self.pay(interest, |b| &mut b.interest);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::tier_level;
    #[test]
    fn wages_and_values_rise_with_strength() {
        let mut last = 0;
        for rating in 45..93 {
            let wage = market_wage(rating as f32);
            assert!(wage >= last, "{rating}: {wage} after {last}");
            last = wage;
        }
        assert_eq!(market_value(58., 60., 25), 0);
        assert!(market_value(83., 88., 21) > market_value(83., 83., 31) * 2);
    }
    #[test]
    fn an_ordinary_season_roughly_breaks_even() {
        for tier in 0..6 {
            let size = [12., 12., 14., 16., 18., 18.][tier];
            let tickets = usual_crowd(tier) * fair_price(tier) as f32 * (size - 1.);
            let wages =
                market_wage(tier_level(tier)) as f32 * crate::world::squad_size(tier) as f32 * 34.;
            let profit = tickets + PARTNERS[tier] - RUNNING[tier] - wages;
            let share = profit / (tickets + PARTNERS[tier]);
            assert!((-0.08..0.14).contains(&share), "tier {tier}: {share:.3}");
        }
    }
}
