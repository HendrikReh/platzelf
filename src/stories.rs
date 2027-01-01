//! Written events between the matches. The stories, their conditions and consequences
//! live in assets/text/stories.json. This file casts them and carries out what follows.
use crate::{
    club::round_sum,
    life::{Harm, Injury, Trait},
    market::{LARGEST, SMALLEST},
    model::{Game, Player},
    text::{lang, money},
    week::{CARDS, News, Topic},
    world::{DAYS, MOVERS, TIERS},
};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

const SOURCE: &str = include_str!("../assets/text/stories.json");
/// Chance of a new story in an ordinary week.
const RATE: f32 = 0.6;

/// German and English.
type Words = [String; 2];
fn word(w: &Words) -> &str {
    &w[lang() as usize]
}
/// Who the story is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Cast {
    Any,
    Star,
    Scorer,
    Veteran,
    Youngster,
    Injured,
    Leader,
    Hothead,
    Joker,
    Casual,
    Foreign,
    /// Somebody who played here for years and has stopped.
    Former,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Need {
    Home,
    Away,
    Derby,
    Winning,
    Losing,
    WonLast,
    LostLast,
    Promotion,
    Struggle,
}
/// What an old favourite does after coming back.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Post {
    Youth,
    Coach,
    Scout,
}
impl Post {
    pub fn name(self) -> &'static str {
        tr!(["post.youth", "post.coach", "post.scout"][self as usize])
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Helper {
    pub id: u32,
    pub name: String,
    pub face: u32,
    pub nation: usize,
    pub post: Post,
    pub since: usize,
    pub wage: i32,
}
/// Everything an answer can change. Money is counted in shares of the story's sum.
#[derive(Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Deed {
    pub money: f32,
    pub team: f32,
    pub morale: f32,
    pub other: f32,
    pub trust: f32,
    pub fame: f32,
    pub fitness: f32,
    pub crowd: f32,
    /// Skills of the person, of the second person and of everybody up to 21.
    pub growth: f32,
    pub other_growth: f32,
    pub young: f32,
    /// Talents who join from the youth teams.
    pub youth: usize,
    /// Weeks added to or taken from an injury.
    pub weeks: i8,
    pub other_weeks: i8,
    /// Matches missed for private reasons.
    pub away: u8,
    /// How much opponents forget about the usual tactics.
    pub secret: f32,
    pub wage: f32,
    pub gain: Option<Trait>,
    pub lose: Option<Trait>,
    pub other_gain: Option<Trait>,
    pub hire: Option<Post>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Who {
    #[default]
    Name,
    Other,
}
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Next {
    story: String,
    weeks: [usize; 2],
    odds: f32,
    #[serde(default)]
    who: Who,
}
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct End {
    odds: f32,
    text: Words,
    #[serde(default, rename = "do")]
    deed: Deed,
    #[serde(default)]
    next: Vec<Next>,
}
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Answer {
    say: Words,
    ends: Vec<End>,
}
fn whole_season() -> [usize; 2] {
    [0, DAYS - 1]
}
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Story {
    id: String,
    tiers: [usize; 2],
    cast: Option<Cast>,
    other: Option<Cast>,
    #[serde(default = "whole_season")]
    days: [usize; 2],
    #[serde(default)]
    needs: Vec<Need>,
    /// Size of the sums in weekly wage budgets.
    #[serde(default)]
    sum: f32,
    /// At most once in a career.
    #[serde(default)]
    once: bool,
    /// Only happens as a consequence of another story.
    #[serde(default)]
    follows: bool,
    /// The person may have moved on by then.
    #[serde(default)]
    anywhere: bool,
    /// What the assistant would answer.
    #[serde(default)]
    usual: usize,
    title: Words,
    body: Words,
    options: Vec<Answer>,
}
pub fn all() -> &'static [Story] {
    static LIST: OnceLock<Vec<Story>> = OnceLock::new();
    LIST.get_or_init(|| serde_json::from_str(SOURCE).expect("the story file is valid JSON"))
}
/// Saves name a story by this number, so the file can be sorted and extended freely.
pub fn number(id: &str) -> u32 {
    id.bytes()
        .fold(2166136261, |h, b| (h ^ u32::from(b)).wrapping_mul(16777619))
}
pub fn story(code: u32) -> Option<&'static Story> {
    all().iter().find(|s| number(&s.id) == code)
}
impl Story {
    fn code(&self) -> u32 {
        number(&self.id)
    }
    /// The highest bill any answer can bring.
    fn bill(&self) -> f32 {
        let ends = self.options.iter().flat_map(|o| &o.ends);
        -ends.map(|e| e.deed.money).fold(0., f32::min)
    }
}
/// The names a story is told with.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Facts {
    pub name: String,
    pub other: String,
    pub club: usize,
    pub rival: usize,
    pub sum: i32,
}
impl Facts {
    fn tell(&self, words: &Words, short: bool) -> String {
        let person = |name: &str| {
            if short {
                name.rsplit(' ').next().unwrap_or(name).to_string()
            } else {
                name.to_string()
            }
        };
        let mut text = word(words).to_string();
        for (key, value) in [
            ("{name}", person(&self.name)),
            ("{other}", person(&self.other)),
            ("{club}", crate::europe::name(self.club).into()),
            ("{rival}", crate::europe::name(self.rival).into()),
            ("{sum}", money(self.sum.into())),
        ] {
            text = text.replace(key, &value);
        }
        text
    }
}
/// A story that has found its people and its sum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Scene {
    pub story: u32,
    /// Numbers of the people involved, 0 for nobody.
    pub player: u32,
    pub other: u32,
    pub sum: i32,
}
/// How it ended.
#[derive(Clone, Serialize, Deserialize)]
pub struct Ending {
    pub story: u32,
    pub option: usize,
    pub end: usize,
    pub facts: Facts,
}
impl Ending {
    fn end(&self) -> Option<&'static End> {
        story(self.story)?
            .options
            .get(self.option)?
            .ends
            .get(self.end)
    }
    pub fn text(&self) -> String {
        self.end()
            .map_or_else(String::new, |e| self.facts.tell(&e.text, false))
    }
    /// The consequences in a few words, and whether they are welcome.
    pub fn marks(&self) -> Vec<(String, bool)> {
        let Some(End { deed: d, .. }) = self.end() else {
            return vec![];
        };
        let mut list = vec![];
        if d.money != 0. {
            let sum = i64::from(round_sum(self.facts.sum as f32 * d.money));
            list.push((tr!("mark.money", sum = money(sum)), sum > 0));
        }
        for (value, up, down) in [
            (d.team, "mark.team_up", "mark.team_down"),
            (d.morale, "mark.morale_up", "mark.morale_down"),
            (d.trust, "mark.trust_up", "mark.trust_down"),
            (d.fame, "mark.fame_up", "mark.fame_down"),
            (d.fitness, "mark.fitness_up", "mark.fitness_down"),
            (d.crowd, "mark.crowd_up", "mark.crowd_down"),
            (d.growth + d.young, "mark.growth_up", "mark.growth_down"),
        ] {
            if value != 0. {
                let key = if value > 0. { up } else { down };
                let name = self.facts.name.rsplit(' ').next().unwrap_or_default();
                list.push((crate::text::fill(key, &[("name", &name)]), value > 0.));
            }
        }
        if d.secret > 0. {
            list.push((tr!("mark.secret").into(), true));
        }
        if d.youth > 0 {
            list.push((tr!("mark.youth").into(), true));
        }
        if let Some(post) = d.hire {
            list.push((post.name().into(), true));
        }
        list
    }
}
#[derive(Clone, Serialize, Deserialize)]
struct Pending {
    story: u32,
    player: u32,
    due: usize,
}
/// What has been told, and what is still to come.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Tales {
    pub told: Vec<(u32, usize)>,
    pending: Vec<Pending>,
}
/// A certain story with certain people.
pub fn scene(id: &str, player: u32, other: u32, sum: i32) -> Option<Scene> {
    let s = story(number(id))?;
    Some(Scene {
        story: s.code(),
        player: if s.cast.is_some() { player } else { 0 },
        other: if s.other.is_some() { other } else { 0 },
        sum,
    })
}
/// Every story and every ending with the given people, for checks of the layout.
#[cfg(test)]
pub fn rehearse(player: u32, other: u32, facts: &Facts) -> Vec<(Scene, Vec<Ending>)> {
    let sum = facts.sum;
    let endings = |s: &Story| {
        let mut list = vec![];
        for (option, o) in s.options.iter().enumerate() {
            for end in 0..o.ends.len() {
                list.push(Ending {
                    story: s.code(),
                    option,
                    end,
                    facts: facts.clone(),
                });
            }
        }
        list
    };
    all()
        .iter()
        .map(|s| {
            let scene = scene(&s.id, player, other, sum).expect("comes from the list");
            (scene, endings(s))
        })
        .collect()
}
impl Game {
    /// Matchdays since the beginning of time, for everything that takes a while.
    fn now(&self) -> usize {
        self.year * DAYS + self.day
    }
    /// The closest neighbour, preferably from the same division.
    pub fn neighbour(&self) -> usize {
        let region = self.regions[self.manager];
        let league = self.league();
        (0..self.teams.len())
            .filter(|&id| id != self.manager && self.regions[id] == region)
            .min_by_key(|&id| (self.division_of(id).abs_diff(league), id))
            .unwrap_or(self.live.ids[1 - self.side()])
    }
    fn facts(&self, s: Scene) -> Facts {
        let derby = self.derby(self.live.ids);
        Facts {
            name: self.person(s.player).unwrap_or_default(),
            other: self.person(s.other).unwrap_or_default(),
            club: self.manager,
            rival: if derby {
                self.live.ids[1 - self.side()]
            } else {
                self.neighbour()
            },
            sum: s.sum,
        }
    }
    /// The name of somebody who plays or has played here.
    fn person(&self, id: u32) -> Option<String> {
        if id == 0 {
            return None;
        }
        let known = self.player(id).map(Player::full_name);
        known
            .or_else(|| {
                let old = self.alumni.iter().find(|a| a.id == id)?;
                Some(old.name.clone())
            })
            .or_else(|| {
                let mut all = self.teams.iter().flat_map(|t| &t.players);
                all.find(|p| p.id == id).map(Player::full_name)
            })
    }
    /// Results of the last league matches, newest first: 1 for a win, -1 for a defeat.
    fn form(&self, n: usize) -> Vec<i32> {
        let lines = self.history[self.league()].iter().rev().take(n);
        lines
            .filter_map(|round| round.iter().find(|r| r.ids.contains(&self.manager)))
            .map(|r| {
                let s = usize::from(r.ids[1] == self.manager);
                (r.score[s] - r.score[1 - s]).signum()
            })
            .collect()
    }
    fn holds(&self, need: Need) -> bool {
        let sum = |n| self.form(n).iter().sum::<i32>();
        let last = || {
            let (m, s) = (&self.live, self.side());
            // The next match is already set up, so the last one comes from the table.
            debug_assert!(m.ids[s] == self.manager);
            self.form(1).first().copied().unwrap_or(0)
        };
        let table = self.table(self.league());
        let place = || {
            let own = table.iter().position(|&id| id == self.manager);
            own.unwrap_or(0) + 1
        };
        match need {
            Need::Home => self.side() == 0,
            Need::Away => self.side() == 1,
            Need::Derby => self.derby(self.live.ids),
            Need::Winning => sum(4) >= 3,
            Need::Losing => sum(4) <= -3,
            Need::WonLast => last() > 0,
            Need::LostLast => last() < 0,
            Need::Promotion => self.league() < TIERS - 1 && place() <= MOVERS,
            Need::Struggle => {
                (1..TIERS).contains(&self.league()) && place() > table.len() - MOVERS - 1
            }
        }
    }
    fn find(&mut self, cast: Cast, not: u32) -> Option<u32> {
        let t = self.club();
        if cast == Cast::Former {
            let posts: Vec<u32> = t.helpers.iter().map(|h| h.id).collect();
            let fits: Vec<u32> = self
                .alumni
                .iter()
                .filter(|a| a.club == self.manager && a.games >= 60 && !posts.contains(&a.id))
                .filter(|a| {
                    let years = a.retired.map(|y| self.year.saturating_sub(y));
                    years.is_some_and(|y| (1..=9).contains(&y)) && a.coach.is_none()
                })
                .map(|a| a.id)
                .collect();
            return (!fits.is_empty()).then(|| fits[self.rng.pick(fits.len())]);
        }
        let age = |low: u8, high: u8| move |p: &&Player| (low..=high).contains(&p.age);
        let of = |t: Trait| move |p: &&Player| p.is(t);
        let all = || t.players.iter().filter(|p| p.id != not && !p.leaving);
        let healthy = || all().filter(|p| p.injury.is_none());
        let fits: Vec<u32> = match cast {
            Cast::Any => healthy().map(|p| p.id).collect(),
            Cast::Star => {
                let best = healthy().max_by(|a, b| a.overall().total_cmp(&b.overall()));
                best.map(|p| p.id).into_iter().collect()
            }
            Cast::Scorer => {
                let best = healthy().filter(|p| p.goals > 3).max_by_key(|p| p.goals);
                best.map(|p| p.id).into_iter().collect()
            }
            Cast::Veteran => healthy().filter(age(31, 99)).map(|p| p.id).collect(),
            Cast::Youngster => healthy().filter(age(0, 20)).map(|p| p.id).collect(),
            Cast::Injured => all()
                .filter(|p| {
                    p.injury
                        .is_some_and(|i| i.weeks > 2 && i.harm != Harm::Away)
                })
                .map(|p| p.id)
                .collect(),
            Cast::Leader => healthy().filter(of(Trait::Leader)).map(|p| p.id).collect(),
            Cast::Hothead => healthy().filter(of(Trait::Hothead)).map(|p| p.id).collect(),
            Cast::Joker => healthy().filter(of(Trait::Joker)).map(|p| p.id).collect(),
            Cast::Casual => healthy().filter(of(Trait::Casual)).map(|p| p.id).collect(),
            Cast::Foreign => healthy()
                .filter(|p| p.nation != t.nation)
                .map(|p| p.id)
                .collect(),
            Cast::Former => unreachable!("handled above"),
        };
        (!fits.is_empty()).then(|| fits[self.rng.pick(fits.len())])
    }
    /// Give a story its people. Nothing happens when somebody is missing.
    fn stage(&mut self, s: &Story, player: Option<u32>) -> Option<Scene> {
        if !s.needs.iter().all(|&n| self.holds(n)) {
            return None;
        }
        let player = match (player, s.cast) {
            (Some(id), _) if id != 0 => id,
            (_, Some(cast)) => self.find(cast, 0)?,
            _ => 0,
        };
        let other = match s.other {
            Some(cast) => self.find(cast, player)?,
            None => 0,
        };
        let sum = round_sum(self.board.wages() as f32 * s.sum);
        Some(Scene {
            story: s.code(),
            player,
            other,
            sum,
        })
    }
    /// About every other matchday something happens that is not in any timetable.
    pub(crate) fn tell_story(&mut self) {
        if self.midweek || self.cards.len() >= CARDS || self.dismissed.is_some() {
            return;
        }
        let now = self.now();
        while let Some(i) = self.tales.pending.iter().position(|p| p.due <= now) {
            let p = self.tales.pending.remove(i);
            let Some(s) = story(p.story) else { continue };
            if p.player != 0 && self.person(p.player).is_none() {
                continue;
            }
            // Most sequels only make sense while the person is still here.
            if p.player != 0 && !s.anywhere && self.player(p.player).is_none() {
                continue;
            }
            if let Some(scene) = self.stage(s, Some(p.player)) {
                self.perform(scene);
                return;
            }
        }
        if self.rng.unit() > RATE {
            return;
        }
        let tier = self.club().tier;
        let cash = self.club().money as f32;
        let budget = self.board.wages() as f32;
        let mut pool: Vec<(f32, &Story)> = all()
            .iter()
            .filter(|s| !s.follows && (s.tiers[0]..=s.tiers[1]).contains(&tier))
            .filter(|s| (s.days[0]..=s.days[1]).contains(&self.day))
            .filter(|s| s.bill() * s.sum * budget * 1.1 <= cash || s.bill() == 0.)
            .filter_map(|s| {
                let code = s.code();
                let last = self.tales.told.iter().rev().find(|t| t.0 == code);
                let fresh = match last.map(|t| self.year - t.1) {
                    None => 1.,
                    _ if s.once => return None,
                    Some(0) => return None,
                    Some(1) => 0.03,
                    Some(2) => 0.25,
                    Some(3) => 0.6,
                    _ => 1.,
                };
                // What belongs to this very moment goes first.
                let moment = if !s.needs.is_empty() || s.cast == Some(Cast::Former) {
                    2.5
                } else {
                    1.
                };
                Some((fresh * moment, s))
            })
            .collect();
        while !pool.is_empty() {
            let total: f32 = pool.iter().map(|p| p.0).sum();
            let mut roll = self.rng.unit() * total;
            let i = pool
                .iter()
                .position(|p| {
                    roll -= p.0;
                    roll <= 0.
                })
                .unwrap_or(pool.len() - 1);
            let (_, s) = pool.swap_remove(i);
            if let Some(scene) = self.stage(s, None) {
                self.perform(scene);
                return;
            }
        }
    }
    fn perform(&mut self, scene: Scene) {
        self.tales.told.push((scene.story, self.year));
        if self.tales.told.len() > 400 {
            self.tales.told.remove(0);
        }
        self.cards.push(crate::week::Card::new(Topic::Story(scene)));
    }
    pub fn scene_words(&self, scene: Scene) -> crate::week::Wording {
        let facts = self.facts(scene);
        let Some(s) = story(scene.story) else {
            return crate::week::Wording {
                title: String::new(),
                body: String::new(),
                options: vec![tr!("card.ultimatum_ok").into()],
            };
        };
        crate::week::Wording {
            title: facts.tell(&s.title, false),
            body: facts.tell(&s.body, false),
            options: s.options.iter().map(|o| facts.tell(&o.say, true)).collect(),
        }
    }
    pub(crate) fn usual_answer(&self, scene: Scene) -> usize {
        story(scene.story).map_or(0, |s| s.usual)
    }
    /// Carry out an answer and plan what may come of it later.
    pub(crate) fn act_out(&mut self, scene: Scene, option: usize) -> Option<Ending> {
        let s = story(scene.story)?;
        let option = option.min(s.options.len() - 1);
        let ends = &s.options[option].ends;
        let mut roll = self.rng.unit() * ends.iter().map(|e| e.odds).sum::<f32>();
        let end = ends
            .iter()
            .position(|e| {
                roll -= e.odds;
                roll <= 0.
            })
            .unwrap_or(ends.len() - 1);
        let ending = Ending {
            story: scene.story,
            option,
            end,
            facts: self.facts(scene),
        };
        for next in &ends[end].next {
            if self.rng.unit() < next.odds {
                let span = next.weeks[1] - next.weeks[0] + 1;
                let due = self.now() + next.weeks[0] + self.rng.pick(span);
                self.tales.pending.push(Pending {
                    story: number(&next.story),
                    player: match next.who {
                        Who::Name => scene.player,
                        Who::Other => scene.other,
                    },
                    due,
                });
            }
        }
        self.apply(&ends[end].deed, scene);
        Some(ending)
    }
    fn apply(&mut self, d: &Deed, scene: Scene) {
        self.note_eleven();
        let sum = round_sum(scene.sum as f32 * d.money);
        if sum != 0 {
            let t = &mut self.teams[self.manager];
            t.money = t.money.saturating_add(sum);
            self.books.extras += sum;
        }
        self.board.trust = (self.board.trust + d.trust).clamp(1., 100.);
        self.fame = (self.fame + d.fame).clamp(0., 100.);
        for (_, weight) in &mut self.habits {
            *weight *= 1. - d.secret;
        }
        let t = &mut self.teams[self.manager];
        t.buzz = (t.buzz + d.crowd).clamp(-0.25, 0.3);
        for p in &mut t.players {
            p.cheer(d.team);
            p.fitness = (p.fitness + d.fitness).clamp(40., 100.);
            if p.age <= 21 && d.young != 0. {
                p.learn(d.young);
            }
            if p.id == scene.player {
                p.cheer(d.morale);
                p.learn(d.growth);
                p.nurse(d.weeks);
                if d.away > 0 && p.injury.is_none() {
                    p.injury = Some(Injury {
                        harm: Harm::Away,
                        weeks: d.away,
                        told: true,
                    });
                }
                p.wage = round_sum(p.wage as f32 * (1. + d.wage));
                p.change(d.gain, d.lose);
            } else if p.id == scene.other {
                p.cheer(d.other);
                p.learn(d.other_growth);
                p.nurse(d.other_weeks);
                p.change(d.other_gain, None);
            }
        }
        if let Some(post) = d.hire
            && let Some(a) = self.alumni.iter().find(|a| a.id == scene.player)
        {
            let helper = Helper {
                id: a.id,
                name: a.name.clone(),
                face: a.face,
                nation: a.nation,
                post,
                since: self.year,
                wage: scene.sum.max(1),
            };
            let t = &mut self.teams[self.manager];
            // One person per post: whoever did the job before retires for good.
            t.helpers.retain(|h| h.post != post);
            t.helpers.push(helper);
        }
        let mut names = vec![];
        for _ in 0..d.youth {
            if self.club().players.len() < LARGEST {
                names.push(self.discover(self.manager, 0.));
            }
        }
        if !names.is_empty() {
            self.tell(News::Youth {
                names: names.join(", "),
                golden: false,
            });
        }
        debug_assert!(self.club().players.len() >= SMALLEST.min(11));
        self.refresh_live();
    }
}
impl crate::model::Team {
    pub fn has(&self, post: Post) -> bool {
        self.helpers.iter().any(|h| h.post == post)
    }
}
impl Player {
    /// Add to every skill, and move the ceiling where it is reached.
    fn learn(&mut self, step: f32) {
        if step == 0. {
            return;
        }
        for v in self.profile.trainable() {
            *v = (*v + step).clamp(8., 99.);
        }
        self.potential = self.potential.max(self.overall());
    }
    fn nurse(&mut self, weeks: i8) {
        if weeks > 0 {
            let old = self.injury.unwrap_or(Injury {
                harm: Harm::Strain,
                weeks: 0,
                told: true,
            });
            self.injury = Some(Injury {
                weeks: old.weeks.saturating_add(weeks as u8),
                ..old
            });
        } else if let Some(i) = &mut self.injury {
            i.weeks = i.weeks.saturating_sub(weeks.unsigned_abs()).max(1);
        }
    }
    /// Character can change, but nobody has more than two lasting traits.
    fn change(&mut self, gain: Option<Trait>, lose: Option<Trait>) {
        if let Some(lose) = lose {
            self.traits.retain(|&t| t != lose);
        }
        if let Some(gain) = gain
            && self.traits.iter().all(|t| !gain.against(*t))
        {
            self.traits.insert(0, gain);
            self.traits.truncate(2);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{longrun::autopilot, text};
    use std::collections::{BTreeMap, BTreeSet};

    fn holes(text: &str) -> BTreeSet<&str> {
        text.split('{')
            .skip(1)
            .map(|part| part.split('}').next().expect("closed bracket"))
            .collect()
    }
    #[test]
    fn stories_are_complete_in_both_languages() {
        let codes: BTreeSet<u32> = all().iter().map(Story::code).collect();
        assert_eq!(codes.len(), all().len(), "two stories share a number");
        assert!(all().len() >= 60);
        let mut targets = BTreeSet::new();
        for s in all() {
            let mut known = BTreeSet::from(["club", "rival"]);
            if s.cast.is_some() {
                known.insert("name");
            }
            if s.other.is_some() {
                known.insert("other");
            }
            if s.sum > 0. {
                known.insert("sum");
            }
            let check = |w: &Words| {
                assert!(w.iter().all(|t| !t.trim().is_empty()), "{}", s.id);
                assert_eq!(holes(&w[0]), holes(&w[1]), "{}", s.id);
                assert!(holes(&w[0]).is_subset(&known), "{}: {}", s.id, w[0]);
            };
            check(&s.title);
            check(&s.body);
            assert!((2..=3).contains(&s.options.len()), "{}", s.id);
            assert!(s.usual < s.options.len() && s.tiers[1] < TIERS, "{}", s.id);
            for o in &s.options {
                check(&o.say);
                assert!(!o.ends.is_empty());
                for e in &o.ends {
                    check(&e.text);
                    assert!(
                        e.odds > 0. && (e.deed.money == 0. || s.sum > 0.),
                        "{}",
                        s.id
                    );
                    assert!(e.deed.morale == 0. || s.cast.is_some(), "{}", s.id);
                    assert!(e.deed.other == 0. || s.other.is_some(), "{}", s.id);
                    for n in &e.next {
                        assert!(n.weeks[0] > 0 && n.weeks[1] >= n.weeks[0]);
                        targets.insert(number(&n.story));
                    }
                }
            }
        }
        for s in all() {
            assert_eq!(s.follows, targets.contains(&s.code()), "{}", s.id);
        }
        for tier in 0..TIERS {
            let here = |s: &&Story| !s.follows && (s.tiers[0]..=s.tiers[1]).contains(&tier);
            assert!(all().iter().filter(here).count() >= 30, "division {tier}");
        }
    }
    #[test]
    fn every_ending_can_be_carried_out() {
        text::set(text::Lang::De);
        let base = Game::new();
        for s in all() {
            for option in 0..s.options.len() {
                for try_ in 0..6 {
                    let mut g = base.clone();
                    g.rng.0 = 1000 + try_;
                    let player = g.club().players[4].id;
                    let scene = Scene {
                        story: s.code(),
                        player: if s.cast.is_some() { player } else { 0 },
                        other: if s.other.is_some() {
                            g.club().players[9].id
                        } else {
                            0
                        },
                        sum: 500,
                    };
                    let before = (g.club().money, g.books.extras);
                    let end = g.act_out(scene, option).unwrap();
                    assert!(!end.text().contains('{'), "{}", end.text());
                    for (mark, _) in end.marks() {
                        assert!(!mark.contains('{'), "{mark}");
                    }
                    assert_eq!(g.club().money - before.0, g.books.extras - before.1);
                    let line = g.live.line[g.side()];
                    assert!(line.iter().all(|&p| g.club().players[p].available()));
                    assert!((15..=LARGEST).contains(&g.club().players.len()));
                }
            }
        }
    }
    #[test]
    fn stories_come_regularly_and_rarely_return() {
        text::set(text::Lang::De);
        for mut g in [Game::new(), Game::professional(0, 0)] {
            let first = g.year;
            while g.year < first + 4 {
                autopilot(&mut g);
            }
            let mut seasons: BTreeMap<usize, Vec<u32>> = BTreeMap::new();
            for &(story, year) in &g.tales.told {
                seasons.entry(year).or_default().push(story);
            }
            for year in first..first + 4 {
                let told = seasons.get(&year).cloned().unwrap_or_default();
                assert!((8..=26).contains(&told.len()), "{year}: {}", told.len());
                let different: BTreeSet<_> = told
                    .iter()
                    .filter(|&&c| !story(c).unwrap().follows)
                    .collect();
                let fresh = told.iter().filter(|&&c| !story(c).unwrap().follows);
                assert_eq!(different.len(), fresh.count(), "repeated within a season");
            }
        }
    }
    #[test]
    fn decisions_come_back_later() {
        text::set(text::Lang::De);
        let mut g = Game::new();
        let roof = all().iter().find(|s| s.id == "roof").unwrap();
        let again = number("roof_again");
        let scene = Scene {
            story: roof.code(),
            player: 0,
            other: 0,
            sum: 1000,
        };
        while g.tales.pending.is_empty() {
            g.act_out(scene, 2).unwrap();
        }
        for _ in 0..24 {
            autopilot(&mut g);
        }
        assert!(g.tales.told.iter().any(|t| t.0 == again));
    }
}
