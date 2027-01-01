//! What happened, what needs an answer and what the assistant takes care of.
use crate::{
    club::round_sum,
    grounds::Facility,
    life::{Harm, Trait},
    model::{Game, Player},
    text::money,
    training::{Drill, Week},
    world::{division_name, rotation},
};
use serde::{Deserialize, Serialize};

/// Facts are stored and worded in the current language when they are shown.
#[derive(Clone, Serialize, Deserialize)]
pub enum News {
    Retired {
        name: String,
        age: u8,
        games: u32,
        goals: u32,
    },
    Youth {
        names: String,
        golden: bool,
    },
    Expired {
        name: String,
    },
    Helpers {
        names: String,
    },
    Joined {
        name: String,
        from: Option<usize>,
    },
    Left {
        name: String,
        club: usize,
    },
    Injured {
        name: String,
        harm: Harm,
        weeks: u8,
    },
    Back {
        name: String,
    },
    Moved {
        name: String,
        from: usize,
        to: usize,
    },
    Season {
        league: usize,
        place: usize,
    },
    Window {
        open: bool,
    },
    Answered(Outcome),
    Saved,
    Sacked {
        club: usize,
    },
    Hired {
        club: usize,
    },
    DebtCleared,
    /// Money pours into a club that is tired of the same champion.
    Backer {
        club: usize,
    },
    Built {
        what: Facility,
        level: u8,
    },
    Cup {
        club: usize,
        round: usize,
        won: bool,
    },
    Outbid {
        name: String,
        club: usize,
    },
    Derby {
        club: usize,
        won: bool,
    },
    NewCoach {
        name: String,
        club: usize,
    },
    RivalMoves {
        name: String,
        club: usize,
    },
    RivalRetired {
        name: String,
    },
    /// A former player becomes a coach.
    Pupil {
        name: String,
    },
    Challenge {
        done: bool,
    },
    Deducted {
        points: i32,
    },
    ForcedSale {
        name: String,
        fee: i32,
    },
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Item {
    pub year: usize,
    pub day: usize,
    pub news: News,
}
impl News {
    pub fn text(&self) -> String {
        let club = |id: usize| crate::europe::name(id);
        match self {
            News::Retired {
                name,
                age,
                games,
                goals,
            } => tr!(
                "news.retired",
                name = name,
                age = age,
                games = games,
                goals = goals
            ),
            News::Youth { names, golden } => {
                if *golden {
                    tr!("news.youth_golden", names = names)
                } else {
                    tr!("news.youth", names = names)
                }
            }
            News::Expired { name } => tr!("news.expired", name = name),
            News::Helpers { names } => tr!("news.helpers", names = names),
            News::Joined { name, from } => match from {
                Some(id) => tr!("news.joined_from", name = name, club = club(*id)),
                None => tr!("news.joined", name = name),
            },
            News::Left { name, club: id } => tr!("news.left", name = name, club = club(*id)),
            News::Injured { name, harm, weeks } => {
                let harm = crate::life::Injury::new(*harm, *weeks).name();
                if *weeks == 1 {
                    tr!("news.injured_week", name = name, harm = harm)
                } else {
                    tr!("news.injured", name = name, harm = harm, n = weeks)
                }
            }
            News::Back { name } => tr!("news.back", name = name),
            News::Moved { name, from, to } => {
                tr!(
                    "news.moved",
                    name = name,
                    from = club(*from),
                    to = club(*to)
                )
            }
            News::Season { league, place } => {
                tr!(
                    "news.season",
                    league = division_name(*league),
                    place = place
                )
            }
            News::Window { open: true } => tr!("news.window_open").into(),
            News::Window { open: false } => tr!("news.window_closed").into(),
            News::Answered(o) => o.text(),
            News::Saved => tr!("news.saved").into(),
            News::Sacked { club: id } => tr!("news.sacked", club = club(*id)),
            News::Hired { club: id } => tr!("news.hired", club = club(*id)),
            News::DebtCleared => tr!("news.debt_cleared").into(),
            News::Backer { club } => tr!("news.backer", club = crate::europe::name(*club)),
            News::Built { what, level } => tr!("news.built", name = what.name(), n = level),
            News::Cup {
                club: id,
                round,
                won,
            } => match (won, round) {
                (true, 6) => tr!("news.cup_won").into(),
                (true, _) => tr!(
                    "news.cup_through",
                    club = club(*id),
                    round = crate::cup::round_name(round + 1)
                ),
                _ => tr!("news.cup_out", club = club(*id)),
            },
            News::Outbid { name, club: id } => {
                tr!("news.outbid", name = name, club = club(*id))
            }
            News::Derby {
                club: id,
                won: true,
            } => tr!("news.derby_won", club = club(*id)),
            News::Derby { club: id, .. } => tr!("news.derby_lost", club = club(*id)),
            News::NewCoach { name, club: id } => {
                tr!("news.new_coach", name = name, club = club(*id))
            }
            News::RivalMoves { name, club: id } => {
                tr!("news.rival_moves", name = name, club = club(*id))
            }
            News::RivalRetired { name } => tr!("news.rival_retired", name = name),
            News::Pupil { name } => tr!("news.pupil", name = name),
            News::Challenge { done: true } => tr!("news.challenge_done").into(),
            News::Challenge { .. } => tr!("news.challenge_lost").into(),
            News::Deducted { points } => tr!("news.deducted", n = points),
            News::ForcedSale { name, fee } => {
                if *fee == 0 {
                    tr!("news.forced_release", name = name)
                } else {
                    tr!(
                        "news.forced_sale",
                        name = name,
                        fee = money(i64::from(*fee))
                    )
                }
            }
        }
    }
}
/// Short explanations when something first matters. One at a time, first season only.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Hint {
    Welcome,
    Cards,
    Window,
    Injury,
    Morale,
    Training,
    Potential,
    Money,
    Contract,
    Table,
    Board,
    Tactics,
    Habits,
    Rivals,
    Grounds,
    Stories,
}
impl Hint {
    pub fn text(self) -> &'static str {
        tr!([
            "hint.welcome",
            "hint.cards",
            "hint.window",
            "hint.injury",
            "hint.morale",
            "hint.training",
            "hint.potential",
            "hint.money",
            "hint.contract",
            "hint.table",
            "hint.board",
            "hint.tactics",
            "hint.habits",
            "hint.rivals",
            "hint.grounds",
            "hint.stories",
        ][self as usize])
    }
}
/// A question the manager can answer. Unanswered ones go to the assistant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Topic {
    Approach {
        player: u32,
        club: usize,
        fee: i32,
    },
    Unhappy {
        player: u32,
    },
    Tip {
        player: u32,
    },
    Contract {
        player: u32,
        wage: i32,
        years: usize,
    },
    /// The board wants to agree the season target.
    Target,
    Ultimatum,
    Debt,
    Build {
        what: Facility,
    },
    Job {
        club: usize,
    },
    /// Something that is not in any timetable.
    Story(crate::stories::Scene),
}
impl Topic {
    pub fn player(self) -> Option<u32> {
        match self {
            Self::Approach { player, .. }
            | Self::Unhappy { player }
            | Self::Tip { player }
            | Self::Contract { player, .. } => Some(player),
            Self::Story(scene) => (scene.player != 0).then_some(scene.player),
            Self::Target | Self::Ultimatum | Self::Debt | Self::Build { .. } | Self::Job { .. } => {
                None
            }
        }
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub enum Outcome {
    Leaves { name: String, club: usize },
    Stays { name: String },
    StaysAngry { name: String },
    BidRaised { name: String, club: usize, fee: i32 },
    BidGone { club: usize },
    Promised { name: String },
    Calmed { name: String },
    Sulks { name: String },
    Look,
    Later,
    Extended { name: String, year: usize },
    NoDeal { name: String },
    Released { name: String },
    Agreed { place: usize },
    Noted,
    Loan { sum: i32 },
    Building { what: Facility, weeks: u8 },
    Hired,
    Declined { club: usize },
    Story(crate::stories::Ending),
}
impl Outcome {
    pub fn text(&self) -> String {
        let of = |id: &usize| crate::europe::name(*id);
        match self {
            Self::Building { what, weeks } => {
                tr!("outcome.building", name = what.name(), n = weeks)
            }
            Self::Leaves { name, club } => tr!("outcome.leaves", name = name, club = of(club)),
            Self::Stays { name } => tr!("outcome.stays", name = name),
            Self::StaysAngry { name } => tr!("outcome.stays_angry", name = name),
            Self::BidRaised { name, club, fee } => tr!(
                "outcome.bid_raised",
                name = name,
                club = of(club),
                fee = money(i64::from(*fee))
            ),
            Self::BidGone { club } => tr!("outcome.bid_gone", club = of(club)),
            Self::Promised { name } => tr!("outcome.promised", name = name),
            Self::Calmed { name } => tr!("outcome.calmed", name = name),
            Self::Sulks { name } => tr!("outcome.sulks", name = name),
            Self::Extended { name, year } => tr!("outcome.extended", name = name, year = year),
            Self::NoDeal { name } => tr!("outcome.no_deal", name = name),
            Self::Released { name } => tr!("outcome.released", name = name),
            Self::Agreed { place } => tr!("outcome.agreed", n = place),
            Self::Noted | Self::Hired => tr!("outcome.noted").into(),
            Self::Loan { sum } => tr!("outcome.loan", sum = money(i64::from(*sum))),
            Self::Declined { club } => tr!("outcome.declined", club = of(club)),
            Self::Story(ending) => ending.text(),
            Self::Look => tr!("outcome.look").into(),
            Self::Later => tr!("outcome.later").into(),
        }
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Card {
    pub topic: Topic,
    pub outcome: Option<Outcome>,
}
impl Card {
    pub fn new(topic: Topic) -> Self {
        Self {
            topic,
            outcome: None,
        }
    }
}
pub struct Wording {
    pub title: String,
    pub body: String,
    pub options: Vec<String>,
}
pub const CARDS: usize = 3;

impl Game {
    pub fn tell(&mut self, news: News) {
        self.news.push(Item {
            year: self.year,
            day: self.day,
            news,
        });
        if self.news.len() > 60 {
            self.news.remove(0);
        }
    }
    pub fn player(&self, id: u32) -> Option<&Player> {
        self.club().players.iter().find(|p| p.id == id)
    }
    pub(crate) fn player_mut(&mut self, id: u32) -> Option<&mut Player> {
        self.teams[self.manager]
            .players
            .iter_mut()
            .find(|p| p.id == id)
    }
    /// The assistant's varied training plan for the coming week.
    pub fn proposal(&self) -> Week {
        let days = self.gap(self.manager);
        let mut week = rotation(self.club().blocks, days);
        if self.reports.last().is_some_and(|r| r.tired >= 3) {
            week.0[0] = Drill::Recovery;
        }
        week
    }
    /// Collect news and at most three questions before the next match.
    pub(crate) fn prepare_week(&mut self) {
        for i in 0..self.club().players.len() {
            let p = &mut self.teams[self.manager].players[i];
            let name = p.full_name();
            if let Some(injury) = &mut p.injury
                && !injury.told
            {
                injury.told = true;
                let (harm, weeks) = (injury.harm, injury.weeks);
                self.tell(News::Injured { name, harm, weeks });
            } else if p.back {
                p.back = false;
                self.tell(News::Back { name });
            }
        }
        for (name, from, to) in std::mem::take(&mut self.gossip).into_iter().take(5) {
            self.tell(News::Moved { name, from, to });
        }
        let open = self.window();
        if open != self.window_known {
            self.window_known = open;
            if !open {
                self.complete_squad();
            } else if self.day > 5 {
                self.trade(false);
                self.scout();
                self.refresh_live();
            }
            self.tell(News::Window { open });
        } else if open {
            self.bidders();
            self.search_on();
        }
        self.cards.clear();
        if self.dismissed.is_some() {
            return;
        }
        if !self.board.agreed {
            self.ask(Topic::Target);
        }
        if self.board.ultimatum.is_some_and(|u| u.left == 5) {
            self.ask(Topic::Ultimatum);
        }
        let alarm = matches!(self.board.red, 1 | 2 | 6 | 7);
        if alarm && !self.warned_of_debt {
            self.ask(Topic::Debt);
        }
        self.warned_of_debt = alarm;
        self.job_offers();
        if open {
            self.approaches();
            self.tip();
        }
        self.complaints();
        self.contract_talks();
        // About once in two months the assistant has an idea for the grounds.
        if self.day % 8 == 4
            && !self.midweek
            && let Some(what) = self.suggestion()
        {
            self.ask(Topic::Build { what });
        }
        self.cards.truncate(CARDS);
        self.tell_story();
    }
    /// The next explanation worth reading, if any.
    pub fn hint(&self) -> Option<Hint> {
        if self.year != 2026 {
            return None;
        }
        let players = &self.club().players;
        [
            (Hint::Welcome, true),
            (
                Hint::Board,
                self.cards.iter().any(|c| c.topic == Topic::Target),
            ),
            (Hint::Cards, !self.cards.is_empty()),
            (
                Hint::Stories,
                self.cards
                    .iter()
                    .any(|c| matches!(c.topic, Topic::Story(_))),
            ),
            (Hint::Window, self.window()),
            (Hint::Injury, players.iter().any(|p| p.injury.is_some())),
            (Hint::Training, self.day >= 1),
            (Hint::Tactics, self.day >= 2),
            (Hint::Grounds, self.suggestion().is_some()),
            (Hint::Morale, self.day >= 3),
            (Hint::Habits, self.live.read[self.side()] > 0.35),
            (Hint::Money, self.day >= 5),
            (Hint::Potential, self.day >= 7),
            (Hint::Table, self.day >= 9),
            (
                Hint::Rivals,
                self.live
                    .ids
                    .iter()
                    .any(|&id| self.coach_of(id).is_some_and(|c| c.rival)),
            ),
            (
                Hint::Contract,
                self.cards
                    .iter()
                    .any(|c| matches!(c.topic, Topic::Contract { .. })),
            ),
        ]
        .into_iter()
        .find(|(h, now)| *now && !self.hints.contains(h))
        .map(|(h, _)| h)
    }
    fn ask(&mut self, topic: Topic) {
        self.cards.push(Card::new(topic));
    }
    fn approaches(&mut self) {
        let mut players: Vec<Player> = self.club().players.clone();
        players.sort_by(|a, b| self.wants_away(b).total_cmp(&self.wants_away(a)));
        // Two offers in an ordinary season, up to four after great success.
        let most = 2 + (self.glory / 40.) as usize;
        if self.board.lured >= most {
            return;
        }
        let mut asked = 0;
        if let Some((player, club)) = self.rival_bid()
            && let Some(p) = self.club().players.iter().find(|p| p.id == player)
        {
            let value = self.club().asking(p) as f32;
            let fee = round_sum(value * (0.9 + 0.4 * self.rng.unit()));
            self.ask(Topic::Approach { player, club, fee });
            players.retain(|p| p.id != player);
            asked = 1;
            self.board.lured += 1;
        }
        for p in players {
            if asked == 2 || self.board.lured >= most || self.rng.unit() > self.wants_away(&p) {
                continue;
            }
            if let Some(club) = self.suitor(&p) {
                let value = self.club().asking(&p);
                let fee = if self.club().pro || value > 0 {
                    round_sum(value as f32 * (0.8 + 0.4 * self.rng.unit()))
                } else {
                    0
                };
                self.ask(Topic::Approach {
                    player: p.id,
                    club,
                    fee,
                });
                asked += 1;
                self.board.lured += 1;
            }
        }
    }
    fn tip(&mut self) {
        if self.forbids(0) {
            return;
        }
        // Recommend the candidate who helps most in the thinnest position.
        let t = self.club();
        let best = self
            .candidates
            .iter()
            .filter(|c| !c.closed)
            .map(|c| {
                let mut own: Vec<f32> = t
                    .players
                    .iter()
                    .filter(|p| p.role == c.player.role)
                    .map(|p| p.overall())
                    .collect();
                own.sort_by(|a, b| b.total_cmp(a));
                (
                    c.player.overall() - own.first().copied().unwrap_or(0.),
                    c.player.id,
                )
            })
            .max_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((gain, id)) = best
            && gain > 1.
            && !self.tipped.contains(&id)
        {
            self.tipped.push(id);
            if self.tipped.len() > 20 {
                self.tipped.remove(0);
            }
            self.ask(Topic::Tip { player: id });
        }
    }
    fn complaints(&mut self) {
        let worst = self
            .club()
            .players
            .iter()
            .filter(|p| p.morale < 32. && p.injury.is_none() && p.promise < 2)
            .min_by(|a, b| a.morale.total_cmp(&b.morale))
            .map(|p| p.id);
        if let Some(id) = worst
            && self.rng.unit() < 0.4
        {
            self.ask(Topic::Unhappy { player: id });
        }
    }
    /// From February on, expiring contracts of the more important players come up.
    fn contract_talks(&mut self) {
        if self.midweek || self.day < 20 {
            return;
        }
        let summer = self.year + 1;
        let mut open: Vec<(f32, u32)> = self
            .club()
            .players
            .iter()
            .filter(|p| p.until <= summer && !p.leaving && p.retiring() < 0.5)
            .map(|p| (p.overall() + p.share * 4., p.id))
            .collect();
        open.sort_by(|a, b| b.0.total_cmp(&a.0));
        let turn = if self.club().pro { 0.55 } else { 0.3 };
        for (_, id) in open.into_iter().take(2) {
            if self.rng.unit() < turn {
                let terms = self.demand(self.player(id).expect("just listed"));
                self.ask(Topic::Contract {
                    player: id,
                    wage: terms.wage,
                    years: terms.years,
                });
            }
        }
    }
    pub fn wording(&self, topic: Topic) -> Wording {
        let own = |id: u32| self.player(id).map_or_else(String::new, |p| p.full_name());
        match topic {
            Topic::Approach { player, club, fee } => {
                let name = own(player);
                let rival = self.coach_of(club).filter(|c| c.rival);
                let club = crate::europe::name(club);
                if fee == 0 {
                    Wording {
                        title: tr!("card.leave_title", name = name),
                        body: if let Some(rival) = rival {
                            tr!(
                                "card.leave_rival",
                                coach = rival.name,
                                name = name,
                                club = club
                            )
                        } else {
                            tr!("card.leave_body", name = name, club = club)
                        },
                        options: crate::text::all([
                            "card.leave_go",
                            "card.leave_ask",
                            "card.leave_promise",
                        ])
                        .map(String::from)
                        .to_vec(),
                    }
                } else {
                    Wording {
                        title: tr!("card.bid_title", name = name),
                        body: if let Some(rival) = rival {
                            tr!(
                                "card.bid_rival",
                                coach = rival.name,
                                name = name,
                                club = club,
                                fee = money(i64::from(fee))
                            )
                        } else {
                            tr!(
                                "card.bid_body",
                                name = name,
                                club = club,
                                fee = money(i64::from(fee))
                            )
                        },
                        options: crate::text::all([
                            "card.bid_accept",
                            "card.bid_more",
                            "card.bid_reject",
                        ])
                        .map(String::from)
                        .to_vec(),
                    }
                }
            }
            Topic::Story(scene) => self.scene_words(scene),
            Topic::Unhappy { player } => Wording {
                title: tr!("card.unhappy_title", name = own(player)),
                body: tr!("card.unhappy_body", name = own(player)),
                options: crate::text::all([
                    "card.unhappy_promise",
                    "card.unhappy_talk",
                    "card.unhappy_firm",
                ])
                .map(String::from)
                .to_vec(),
            },
            Topic::Contract {
                player,
                wage,
                years,
            } => Wording {
                title: tr!("card.contract_title", name = own(player)),
                body: tr!(
                    "card.contract_body",
                    name = own(player),
                    year = self.year + 1,
                    wage = money(i64::from(wage)),
                    now = money(i64::from(self.player(player).map_or(0, |p| p.wage))),
                    until = self.year + 1 + years
                ),
                options: crate::text::all([
                    "card.contract_accept",
                    "card.contract_less",
                    "card.contract_end",
                ])
                .map(String::from)
                .to_vec(),
            },
            Topic::Target => {
                let b = &self.board;
                let sum = |i: usize| money(i64::from(b.budgets[i]));
                Wording {
                    title: tr!("card.target_title").into(),
                    body: tr!(
                        "card.target_body",
                        low = sum(0),
                        mid = sum(1),
                        high = sum(2)
                    ),
                    options: b.places.iter().map(|&p| self.place_text(p)).collect(),
                }
            }
            Topic::Ultimatum => {
                let (need, left) = self
                    .board
                    .ultimatum
                    .map_or((0, 0), |u| (u.need - u.won, u.left));
                Wording {
                    title: tr!("card.ultimatum_title").into(),
                    body: tr!("card.ultimatum_body", points = need, n = left),
                    options: vec![tr!("card.ultimatum_ok").into()],
                }
            }
            Topic::Debt => {
                let banned = self.ban_on_transfers;
                let (sum, _) = self.club().loan();
                let mut options = vec![tr!("card.debt_ok").to_string()];
                if self.club().debt == 0 {
                    options.push(tr!("card.debt_loan", sum = money(i64::from(sum))));
                }
                let [title, body] = if banned {
                    ["card.ban_title", "card.ban_body"]
                } else {
                    ["card.debt_title", "card.debt_body"]
                };
                Wording {
                    title: tr!(title).into(),
                    body: tr!(body, sum = money(i64::from(self.club().money))),
                    options,
                }
            }
            Topic::Build { what } => {
                let level = self.club().grounds.level(what) + 1;
                let price = crate::grounds::price(what, level);
                let weeks = crate::grounds::weeks(what, level);
                let more =
                    crate::grounds::upkeep(what, level) - crate::grounds::upkeep(what, level - 1);
                Wording {
                    title: tr!("card.build_title", name = what.name()),
                    body: tr!(
                        "card.build_body",
                        effect = what.effect(level, self.club().tier),
                        n = weeks,
                        cost = money(more.round() as i64)
                    ),
                    options: vec![
                        tr!("card.build_yes", sum = money(i64::from(price))),
                        tr!("card.build_no").into(),
                    ],
                }
            }
            Topic::Job { club } => {
                let league = self.division_of(club);
                Wording {
                    title: tr!("card.job_title", club = crate::europe::name(club)),
                    body: tr!(
                        "card.job_body",
                        league = division_name(league),
                        money = money(i64::from(self.teams[club].money))
                    ),
                    options: crate::text::all(["card.job_accept", "card.job_decline"])
                        .map(String::from)
                        .to_vec(),
                }
            }
            Topic::Tip { player } => {
                let c = self.candidates.iter().find(|c| c.player.id == player);
                let (name, role, reason) = c.map_or((String::new(), "", ""), |c| {
                    (c.player.full_name(), c.player.role.short(), c.reason.text())
                });
                Wording {
                    title: tr!("card.tip_title", name = name),
                    body: tr!("card.tip_body", name = name, role = role, reason = reason),
                    options: crate::text::all(["card.tip_look", "card.tip_later"])
                        .map(String::from)
                        .to_vec(),
                }
            }
        }
    }
    /// Carry out an answer. The card then shows what came of it.
    pub fn decide(&mut self, card: usize, choice: usize) {
        let Some(c) = self.cards.get(card) else {
            return;
        };
        if c.outcome.is_some() {
            return;
        }
        let topic = c.topic;
        let outcome = self.resolve(topic, choice);
        if matches!(outcome, Outcome::Hired) {
            return; // A new club with its own questions.
        }
        if let Outcome::BidRaised { fee, club, .. } = &outcome
            && let Topic::Approach { player, .. } = topic
        {
            // The better offer is on the table and still needs an answer.
            self.cards[card].topic = Topic::Approach {
                player,
                club: *club,
                fee: *fee,
            };
            self.tell(News::Answered(outcome));
            return;
        }
        if !matches!(
            outcome,
            Outcome::Look | Outcome::Later | Outcome::Noted | Outcome::Leaves { .. }
        ) {
            self.tell(News::Answered(outcome.clone()));
        }
        self.cards[card].outcome = Some(outcome);
    }
    fn resolve(&mut self, topic: Topic, choice: usize) -> Outcome {
        let luck = self.rng.unit();
        match topic {
            Topic::Approach { player, club, fee } => {
                let Some(p) = self.player(player) else {
                    return Outcome::Later;
                };
                let name = p.full_name();
                let loyal = p.is(Trait::Loyal);
                let eager = p.is(Trait::Ambitious);
                let bond = p.morale / 100.
                    + if loyal {
                        0.25
                    } else if eager {
                        -0.25
                    } else {
                        0.
                    };
                match (choice, fee) {
                    (0, _) => {
                        self.sell(player, club, fee);
                        Outcome::Leaves { name, club }
                    }
                    (1, 0) if luck < 0.05 + bond * 0.55 => Outcome::Stays { name },
                    (2, 0) if luck < 0.3 + bond * 0.6 => {
                        if let Some(p) = self.player_mut(player) {
                            p.promise = 2;
                            p.cheer(8.);
                        }
                        Outcome::Promised { name }
                    }
                    (_, 0) => {
                        self.sell(player, club, fee);
                        Outcome::Leaves { name, club }
                    }
                    (1, _) if luck < 0.45 => Outcome::BidRaised {
                        name,
                        club,
                        fee: round_sum(fee as f32 * 1.25),
                    },
                    (1, _) => Outcome::BidGone { club },
                    _ => {
                        if bond < 0.55 {
                            if let Some(p) = self.player_mut(player) {
                                p.cheer(-14.);
                            }
                            Outcome::StaysAngry { name }
                        } else {
                            Outcome::Stays { name }
                        }
                    }
                }
            }
            Topic::Unhappy { player } => {
                let Some(p) = self.player_mut(player) else {
                    return Outcome::Later;
                };
                let name = p.full_name();
                match choice {
                    0 => {
                        p.promise = 2;
                        p.cheer(22.);
                        Outcome::Promised { name }
                    }
                    1 if luck < 0.6 => {
                        p.cheer(14.);
                        Outcome::Calmed { name }
                    }
                    1 => Outcome::Sulks { name },
                    _ => {
                        p.cheer(-6.);
                        for other in &mut self.teams[self.manager].players {
                            if other.id != player {
                                other.cheer(0.8);
                            }
                        }
                        Outcome::Sulks { name }
                    }
                }
            }
            Topic::Contract {
                player,
                wage,
                years,
            } => {
                let Some(p) = self.player_mut(player) else {
                    return Outcome::Later;
                };
                let name = p.full_name();
                let bond = 0.15 + p.morale / 160. + if p.is(Trait::Loyal) { 0.25 } else { 0. };
                let wage = match choice {
                    0 => wage,
                    1 if luck < bond => round_sum(wage as f32 * 0.82).max(1),
                    1 => {
                        p.leaving = true;
                        p.cheer(-8.);
                        return Outcome::NoDeal { name };
                    }
                    _ => {
                        p.leaving = true;
                        p.cheer(-12.);
                        return Outcome::Released { name };
                    }
                };
                let terms = crate::market::Terms {
                    fee: 0,
                    wage,
                    years,
                    role: p.promise,
                };
                self.extend(player, terms);
                let year = self.player(player).map_or(0, |p| p.until);
                Outcome::Extended { name, year }
            }
            Topic::Target => {
                let b = &mut self.board;
                b.aim = crate::board::AIMS[choice.min(2)];
                b.agreed = true;
                let place = b.place();
                Outcome::Agreed { place }
            }
            Topic::Ultimatum => Outcome::Noted,
            Topic::Build { what } => {
                if choice == 0 && self.build(what) {
                    let weeks = self.club().grounds.site.map_or(0, |s| s.weeks);
                    Outcome::Building { what, weeks }
                } else {
                    Outcome::Later
                }
            }
            Topic::Debt => {
                if choice == 1 && self.club().debt == 0 {
                    let sum = self.borrow();
                    Outcome::Loan { sum }
                } else {
                    Outcome::Noted
                }
            }
            Topic::Job { club } => {
                if choice == 0 {
                    self.take_over(club);
                    Outcome::Hired
                } else {
                    self.board.trust = (self.board.trust + 4.).min(100.);
                    Outcome::Declined { club }
                }
            }
            Topic::Story(scene) => match self.act_out(scene, choice) {
                Some(ending) => Outcome::Story(ending),
                None => Outcome::Noted,
            },
            Topic::Tip { .. } => {
                if choice == 0 {
                    Outcome::Look
                } else {
                    Outcome::Later
                }
            }
        }
    }
    /// Whatever is still open is answered sensibly by the assistant.
    pub fn delegate_cards(&mut self) {
        for i in 0..self.cards.len() {
            if self.cards[i].outcome.is_none() {
                let choice = match self.cards[i].topic {
                    Topic::Approach { fee: 0, .. } | Topic::Unhappy { .. } => 1,
                    Topic::Approach { .. } => 2,
                    Topic::Tip { .. } | Topic::Target | Topic::Job { .. } => 1,
                    Topic::Story(scene) => self.usual_answer(scene),
                    Topic::Ultimatum | Topic::Debt => 0,
                    // The assistant only closes gaps, bold plans are the manager's.
                    Topic::Build { what } => {
                        let t = self.club();
                        usize::from(t.grounds.level(what) >= crate::grounds::standard(t.tier, what))
                    }
                    Topic::Contract { wage, .. } => {
                        let t = self.club();
                        let old = self.cards[i].topic.player().and_then(|id| self.player(id));
                        let more = wage - old.map_or(0, |p| p.wage);
                        // Too expensive: leave it open and decide in summer.
                        if t.weekly_wages() + more > self.board.wages()
                            || wage > self.board.wages() / 4
                        {
                            continue;
                        }
                        0
                    }
                };
                self.decide(i, choice);
            }
        }
    }
}
