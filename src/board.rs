//! The people above the manager: targets, patience, money worries and offers from elsewhere.
use crate::{
    club::{reserve, round_sum},
    market::SMALLEST,
    model::{Game, Team},
    week::{Card, News, Topic},
    world::{Difficulty, MOVERS, TIERS, division_tier},
};
use serde::{Deserialize, Serialize};

/// How much the manager promises for the season.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Aim {
    Safe,
    #[default]
    Fitting,
    Bold,
}
pub const AIMS: [Aim; 3] = [Aim::Safe, Aim::Fitting, Aim::Bold];
/// The last chance before a dismissal: points from the coming matches.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ultimatum {
    pub need: i32,
    pub won: i32,
    pub left: usize,
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Board {
    pub aim: Aim,
    pub agreed: bool,
    /// Worst acceptable place for each aim.
    pub places: [usize; 3],
    /// Weekly wage budget for each aim.
    pub budgets: [i32; 3],
    /// Transfer fees still available this season for each aim.
    pub purses: [i32; 3],
    pub trust: f32,
    pub ultimatum: Option<Ultimatum>,
    /// Ultimatums survived this season.
    pub warnings: u8,
    /// Weeks in a row with debts, and how far the consequences have gone.
    pub red: u8,
    pub trouble: Trouble,
    /// Place in the previous season, if it was played at the same level.
    pub last: Option<usize>,
    /// Offers other clubs have made for our players this season.
    pub lured: usize,
    /// League matches since the manager arrived.
    pub matches: usize,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Serialize, Deserialize)]
pub enum Trouble {
    #[default]
    None,
    Warned,
    Banned,
    Deducted,
}
/// A job the manager has held.
#[derive(Clone, Serialize, Deserialize)]
pub struct Station {
    pub club: usize,
    pub since: usize,
    pub until: Option<usize>,
    pub sacked: bool,
}
impl Board {
    pub fn place(&self) -> usize {
        self.places[self.aim as usize]
    }
    pub fn wages(&self) -> i32 {
        self.budgets[self.aim as usize]
    }
    pub fn purse(&self) -> i32 {
        self.purses[self.aim as usize]
    }
    pub fn spend(&mut self, fee: i32) {
        for p in &mut self.purses {
            *p = (*p - fee).max(0);
        }
    }
}
impl Difficulty {
    /// How strongly setbacks count against the manager.
    pub fn impatience(self) -> f32 {
        [0.65, 1., 1.3][self as usize]
    }
    pub fn budget(self) -> f32 {
        [1.12, 1., 0.93][self as usize]
    }
    /// Extra strength of players that rivals recruit.
    pub fn recruiting(self) -> f32 {
        [-0.8, 0., 0.9][self as usize]
    }
}
impl Team {
    /// Mean rating of the best eleven.
    pub fn eleven(&self) -> f32 {
        let line = self.lineup();
        line.iter()
            .enumerate()
            .map(|(slot, &p)| self.players[p].rating(self.shape, slot))
            .sum::<f32>()
            / 11.
    }
    /// Reputation a club expects from its manager.
    pub fn standing(&self) -> f32 {
        [8., 21., 36., 51., 67., 83.][self.tier] + 5. * self.wealth
    }
}
/// The worst place that keeps a club of this rank happy, for each aim.
fn places(expected: usize, size: usize) -> [usize; 3] {
    let last_safe = size - MOVERS;
    let fitting = expected.clamp(2, last_safe - 1);
    let bold = fitting.saturating_sub((size / 5).max(2)).max(1);
    let safe = (fitting + size / 6).min(last_safe);
    [safe, fitting, bold]
}
impl Game {
    /// Where the strength of the squads suggests the managed club should finish.
    pub fn expected_place(&self) -> usize {
        let own = self.club().eleven();
        1 + self.divisions[self.league()]
            .iter()
            .filter(|&&id| id != self.manager && self.teams[id].eleven() > own)
            .count()
    }
    /// New season or new club: targets and money for each level of ambition.
    pub(crate) fn plan_season(&mut self) {
        let size = self.divisions[self.league()].len();
        // A club that has just done better than its squad suggests wants to see it again.
        let mut expected = self.expected_place();
        if let Some(last) = self.board.last.filter(|&p| p < expected) {
            expected = (expected + last).div_ceil(2);
        }
        let t = self.club();
        let reference = self.affordable() as f32;
        // Running contracts count, but nobody plans with ruinous ones.
        let now = (t.weekly_wages() as f32).min(reference * 1.25);
        let cash = t.money.max(0) as f32;
        let factor = self.start.level.budget();
        // Below the Landesliga nobody pays transfer fees.
        let pays = t.tier >= 2;
        self.board = Board {
            places: places(expected, size),
            budgets: [(0.95, 1.), (1.03, 1.08), (1.14, 1.17)]
                .map(|(a, b)| round_sum((reference * a).max(now * b))),
            purses: [0.35, 0.55, 0.8].map(|part| {
                if pays {
                    round_sum(cash * part * factor)
                } else {
                    0
                }
            }),
            trust: self.board.trust,
            matches: self.board.matches,
            last: self.board.last,
            lured: 0,
            red: self.board.red,
            trouble: self.board.trouble,
            ..Default::default()
        };
    }
    pub fn standing_order(&self) -> usize {
        self.table(self.league())
            .iter()
            .position(|&id| id == self.manager)
            .unwrap_or(0)
            + 1
    }
    /// After every league week: results, table, money and patience.
    pub(crate) fn board_week(&mut self) {
        if self.dismissed.is_some() {
            return;
        }
        let league = self.league();
        if let Some(line) = self
            .round()
            .and_then(|r| self.history[league].get(r))
            .and_then(|lines| lines.iter().find(|l| l.ids.contains(&self.manager)))
        {
            let s = usize::from(line.ids[1] == self.manager);
            let result = (line.score[s] - line.score[1 - s]).signum();
            self.judge(result);
        }
        self.money_week();
    }
    fn judge(&mut self, result: i32) {
        let harsh = self.start.level.impatience();
        let round = self.round().unwrap_or(0) + 1;
        let rounds = 2 * (self.divisions[self.league()].len() - 1);
        let place = self.standing_order();
        let over = self.club().weekly_wages() > self.board.wages() * 103 / 100;
        let b = &mut self.board;
        b.matches += 1;
        let strict = [0.75, 1., 1.3][b.aim as usize];
        let mut change = match result {
            1 => 2.2,
            0 => -0.1 * harsh,
            _ => -1.9 * harsh * strict,
        };
        if round >= 5 {
            let gap = b.place() as f32 - place as f32;
            change += if gap < 0. {
                (gap * 0.4).max(-2.2) * harsh * strict
            } else {
                (gap * 0.4).min(1.2)
            };
        }
        if over {
            change -= 0.8 * harsh;
        }
        b.trust = (b.trust + change + (55. - b.trust) * 0.03).clamp(0., 100.);
        if let Some(u) = &mut b.ultimatum {
            u.left -= 1;
            u.won += [0, 1, 3][(result + 1) as usize];
            let u = *u;
            if u.won >= u.need {
                b.ultimatum = None;
                b.warnings += 1;
                b.trust = b.trust.max(46.);
                self.tell(News::Saved);
            } else if u.left == 0 {
                self.dismiss();
            }
        } else if b.trust < 27. && round >= 6 && rounds - round >= 6 && b.matches >= 6 {
            let n = rounds as f32 / 2. + 1.;
            let usual = 1.38 + (n / 2. - b.place() as f32) / n * 1.2;
            let need = (5. * usual * (0.75 + 0.15 * harsh)).round() as i32;
            b.ultimatum = Some(Ultimatum {
                need: need.clamp(4, 10),
                won: 0,
                left: 5,
            });
        }
    }
    /// Debts have consequences that grow with every month.
    fn money_week(&mut self) {
        if self.club().money >= 0 {
            if self.board.trouble != Trouble::None {
                self.tell(News::DebtCleared);
            }
            self.board.red = 0;
            self.board.trouble = Trouble::None;
            self.ban_on_transfers = false;
            return;
        }
        let harsh = self.start.level.impatience();
        self.board.red = self.board.red.saturating_add(1);
        self.board.trust = (self.board.trust - 0.9 * harsh).max(0.);
        match self.board.red {
            1 => self.board.trouble = Trouble::Warned,
            6 => {
                self.board.trouble = Trouble::Banned;
                self.ban_on_transfers = true;
                self.forced_sale();
            }
            10 | 14 | 22 | 26 => self.forced_sale(),
            18 => {
                self.board.trouble = Trouble::Deducted;
                self.teams[self.manager].points -= 3;
                self.board.trust = (self.board.trust - 15.).max(0.);
                self.tell(News::Deducted { points: 3 });
            }
            30 => self.dismiss(),
            _ => {}
        }
    }
    /// The board sells whoever brings or saves the most money.
    fn forced_sale(&mut self) {
        if self.club().players.len() <= SMALLEST {
            return;
        }
        let gain =
            |p: &crate::model::Player| self.club().asking(p) as f32 * 0.7 + p.wage as f32 * 20.;
        let Some(p) = self
            .club()
            .players
            .iter()
            .max_by(|a, b| gain(a).total_cmp(&gain(b)))
            .cloned()
        else {
            return;
        };
        let fee = round_sum(self.club().asking(&p) as f32 * 0.7);
        self.tell(News::ForcedSale {
            name: p.full_name(),
            fee,
        });
        let buyer = self.suitor(&p).unwrap_or_else(|| {
            let fits: Vec<usize> = (0..self.teams.len())
                .filter(|&i| {
                    i != self.manager
                        && self.teams[i].nation == self.club().nation
                        && (self.teams[i].level - p.overall()).abs() < 5.
                })
                .collect();
            if fits.is_empty() {
                usize::from(self.manager == 0)
            } else {
                fits[self.rng.pick(fits.len())]
            }
        });
        self.sell(p.id, buyer, fee);
    }
    /// End of a season: how the board and the football world see the result.
    pub(crate) fn season_verdict(&mut self, place: usize, size: usize) {
        let league = self.league();
        let harsh = self.start.level.impatience();
        let target = self.board.place();
        let missed = place.saturating_sub(target) as f32;
        let down = (1..TIERS).contains(&league) && place > size - MOVERS;
        let up = league < TIERS - 1 && place <= MOVERS;
        let bonus = [6., 10., 16.][self.board.aim as usize];
        let b = &mut self.board;
        let old = b.trust;
        b.trust = (old * 0.6 + 60. * 0.4).clamp(0., 100.);
        if missed == 0. {
            b.trust += bonus;
        } else {
            b.trust -= (5. + 16. * missed / size as f32 * 2.) * harsh;
        }
        if up {
            b.trust += 10.;
        }
        if down {
            b.trust -= 14. * harsh;
        }
        b.trust = b.trust.clamp(0., 100.);
        // Nobody is dismissed in summer without a warning during the season.
        let lost = b.trust < 24. && (b.warnings > 0 || b.ultimatum.is_some());
        if !lost {
            b.trust = b.trust.max(30.);
        }
        let expected = b.places[1] as f32;
        let titles = self.cup.winner() == Some(self.manager);
        let performance = ((expected - place as f32) / (size as f32 / 3.)).clamp(-1., 1.);
        let usual = self.club().standing() + 14. * performance;
        self.fame += (usual - self.fame) * 0.35;
        self.fame += match (up, down, place) {
            (true, _, 1) => 8.,
            (true, _, _) => 6.,
            (_, true, _) => -6.,
            (_, _, 1) => 5.,
            _ => 0.,
        };
        self.fame = self.fame.clamp(2., 100.);
        // Success has its price: wages, bids and expectations follow it.
        self.glory = (self.glory * 0.55
            + 30. * performance.max(0.)
            + if place == 1 { 30. } else { 0. }
            + if up { 12. } else { 0. }
            + if titles { 20. } else { 0. })
        .clamp(0., 100.);
        self.board.last = (!up && !down).then_some(place);
        if lost {
            self.dismiss();
        }
    }
    fn dismiss(&mut self) {
        if self.dismissed.is_some() {
            return;
        }
        self.fame = (self.fame - 9.).max(2.);
        self.tell(News::Sacked { club: self.manager });
        self.cards.clear();
        // Three smaller clubs are willing to give the manager another chance.
        let fame = self.fame;
        let mut fits: Vec<(f32, usize)> = self
            .vacancies(0., fame + 3.)
            .into_iter()
            .map(|id| (self.teams[id].standing(), id))
            .collect();
        fits.sort_by(|a, b| b.0.total_cmp(&a.0));
        fits.truncate(12);
        let mut offers = vec![];
        while offers.len() < 3 && !fits.is_empty() {
            let i = self.rng.pick(fits.len());
            offers.push(fits.swap_remove(i).1);
        }
        for &id in &self.divisions[0] {
            if offers.len() < 3 && id != self.manager && !offers.contains(&id) {
                offers.push(id);
            }
        }
        offers.sort_by(|&a, &b| {
            self.teams[b]
                .standing()
                .total_cmp(&self.teams[a].standing())
        });
        self.dismissed = Some(offers);
    }
    /// Clubs whose demands lie in this range of reputation.
    fn vacancies(&self, from: f32, to: f32) -> Vec<usize> {
        let nation = self.club().nation;
        (0..self.teams.len())
            .filter(|&id| {
                let t = &self.teams[id];
                let demand = t.standing();
                id != self.manager
                    && demand > from
                    && demand <= to
                    && (t.nation == nation || t.nation == 0 || self.fame > 74.)
            })
            .collect()
    }
    /// Better clubs call in summer and around the turn of the year.
    pub(crate) fn job_offers(&mut self) {
        if self.midweek || self.board.matches < 10 || self.board.ultimatum.is_some() {
            return;
        }
        let chance = match self.day {
            0 => 0.55,
            16 => 0.3,
            1 | 17 => 0.15,
            _ => return,
        };
        let own = self.club().standing();
        let fits = self.vacancies(own + 5., self.fame + 5.);
        if fits.is_empty() || self.rng.unit() > chance {
            return;
        }
        let club = fits[self.rng.pick(fits.len())];
        self.cards.push(Card::new(Topic::Job { club }));
    }
    /// Leave the current club and start at another one right away.
    pub fn take_over(&mut self, club: usize) {
        let sacked = self.dismissed.take().is_some();
        // The old club still completes a week whose matches are over.
        let played = self.training_due;
        if played {
            self.finish_week();
        }
        self.judge_move();
        let old = self.manager;
        let year = self.year;
        let t = &mut self.teams[old];
        for p in &mut t.players {
            p.wage = 0;
            p.promise = 0;
            p.leaving = false;
        }
        t.debt = 0;
        t.rate = 0;
        t.runs = Default::default();
        t.money = t.money.max(reserve(t.tier, t.wealth) / 2);
        if let Some(s) = self.stations.last_mut() {
            s.until = Some(year);
            s.sacked = sacked;
        }
        self.stations.push(Station {
            club,
            since: year,
            until: None,
            sacked: false,
        });
        self.manager = club;
        self.glory = 0.;
        self.swap_dugouts(club);
        self.fill_benches();
        self.ban_on_transfers = false;
        self.books = Default::default();
        self.books_closed = Default::default();
        self.reports.clear();
        self.progress.clear();
        self.cards.clear();
        self.tipped.clear();
        self.planned = None;
        self.training_due = false;
        let t = &mut self.teams[club];
        t.delegate = true;
        t.runs = Default::default();
        t.sign_all(year);
        self.board = Board {
            trust: 62.,
            ..Default::default()
        };
        self.plan_season();
        self.tell(News::Hired { club });
        self.scout();
        self.reopen(played);
    }
    /// Strength that rivals in the managed club's division look for.
    pub(crate) fn rival_recruiting(&mut self) {
        let shift = self.start.level.recruiting();
        for id in self.divisions[self.league()].clone() {
            if id != self.manager {
                self.teams[id].level += shift;
            }
        }
    }
    /// What a place means in the managed club's division.
    pub fn place_text(&self, place: usize) -> String {
        let league = self.league();
        let size = self.divisions[league].len();
        let top = division_tier(league) == TIERS - 1;
        match place {
            1 => tr!("aim.champion").into(),
            2 if !top => tr!("aim.promotion").into(),
            2..=6 if top => tr!("aim.europe", n = place),
            _ if (1..TIERS).contains(&league) && place == size - MOVERS => tr!("aim.stay").into(),
            _ => tr!("aim.place", n = place),
        }
    }
    /// The highest German level that would hire the manager today.
    pub fn fame_tier(&self) -> usize {
        (0..TIERS)
            .rev()
            .find(|&t| [8., 21., 36., 51., 67., 83.][t] <= self.fame + 5.)
            .unwrap_or(0)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{longrun::autopilot, world::Start};

    #[test]
    fn targets_get_harder_with_ambition() {
        for size in [12, 14, 16, 18] {
            for expected in 1..=size {
                let [safe, fitting, bold] = places(expected, size);
                assert!(bold >= 1 && bold < fitting && fitting < safe && safe <= size - 2);
            }
        }
    }
    #[test]
    fn a_failing_manager_is_warned_before_the_sack() {
        let mut g = Game::new();
        g.board.trust = 20.;
        let mut warned = false;
        for _ in 0..22 {
            g.delegate_cards();
            // Play with the reserve of the reserve: everybody is exhausted.
            for p in &mut g.teams[0].players {
                p.fitness = 25.;
            }
            g.refresh_live();
            g.live.until(5400, &g.teams, None);
            g.live.score = if g.side() == 0 { [0, 3] } else { [3, 0] };
            g.settle();
            g.next();
            warned |= g.board.ultimatum.is_some();
            if let Some(offers) = g.dismissed.clone() {
                assert!(warned, "the warning comes first");
                assert_eq!(offers.len(), 3);
                assert!(offers.iter().all(|&id| id != 0 && g.teams[id].tier <= 1));
                let fame = g.fame;
                g.take_over(offers[0]);
                assert!(g.dismissed.is_none() && g.fame == fame);
                assert_eq!(g.manager, offers[0]);
                assert!(g.live.ids.contains(&offers[0]) && g.live.time == 0);
                assert!(g.club().players.iter().all(|p| p.wage > 0));
                assert!(g.teams[0].players.iter().all(|p| p.wage == 0));
                assert_eq!(g.stations.len(), 2);
                assert!(g.stations[0].sacked && g.stations[1].until.is_none());
                for _ in 0..3 {
                    autopilot(&mut g);
                }
                return;
            }
        }
        panic!("losing everything must cost the job");
    }
    #[test]
    fn a_change_of_clubs_never_repeats_a_matchday() {
        for finished in [false, true] {
            let mut g = Game::new();
            for _ in 0..4 {
                autopilot(&mut g);
            }
            if finished {
                g.live.until(5400, &g.teams, None);
                g.settle();
            }
            let day = g.day;
            g.take_over(60);
            assert_eq!(g.day > day, finished);
            for _ in 0..3 {
                autopilot(&mut g);
            }
            for (d, ids) in g.divisions.iter().enumerate() {
                for &id in ids {
                    let t = &g.teams[id];
                    let games = g.history[d]
                        .iter()
                        .flatten()
                        .filter(|l| l.ids.contains(&id))
                        .count() as i32;
                    assert_eq!(t.wins + t.draws + t.losses, games, "{id}");
                }
                assert!(g.history[d].len() <= g.day + usize::from(g.midweek), "{d}");
            }
        }
    }
    #[test]
    fn reckless_spending_ruins_a_club_within_three_seasons() {
        for club in [0, 60] {
            let mut g = Game::create(Start {
                seed: 5,
                club,
                level: Difficulty::Normal,
                challenge: Default::default(),
            });
            let squad = g.club().players.len();
            let mut worst = Trouble::None;
            let mut banned = false;
            while g.year < 2029 && g.dismissed.is_none() {
                // Results do not matter here, only money does.
                g.board.trust = 90.;
                g.board.ultimatum = None;
                let tier = g.teams[club].tier;
                for p in &mut g.teams[club].players {
                    p.wage = p.wage.max(crate::club::local_wage(p.overall(), tier) * 2);
                }
                autopilot(&mut g);
                worst = if g.board.trouble > worst {
                    g.board.trouble
                } else {
                    worst
                };
                banned |= g.ban_on_transfers;
            }
            assert!(banned && worst >= Trouble::Banned, "{club}: {worst:?}");
            assert!(g.dismissed.is_some() || g.club().players.len() <= squad + 3);
        }
    }
    #[test]
    fn success_makes_bigger_clubs_call() {
        let mut g = Game::new();
        let before = g.fame;
        g.season_verdict(1, 12);
        assert!(g.fame > before + 8.);
        g.board.matches = 22;
        g.cards.clear();
        let mut called = false;
        for _ in 0..30 {
            g.job_offers();
            called |= g
                .cards
                .iter()
                .any(|c| matches!(c.topic, Topic::Job { club } if g.teams[club].tier >= 1));
        }
        assert!(called);
    }
}
