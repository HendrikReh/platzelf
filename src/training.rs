//! Weekly preparation is booked after a match and completed when the calendar advances.
use crate::{
    model::{Game, Team},
    pitch::{Match, Stat},
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Drill {
    Recovery,
    #[default]
    Technique,
    Endurance,
    Finishing,
    Defence,
    Passing,
    Sprint,
    Strength,
    WeakFoot,
    Transition,
    Keeper,
    SetPieces,
}
use Drill::*;
pub const DRILLS: [Drill; 12] = [
    Recovery, Technique, Endurance, Finishing, Defence, Passing, Sprint, Strength, WeakFoot,
    Transition, Keeper, SetPieces,
];
impl Drill {
    pub fn name(self) -> &'static str {
        match self {
            Recovery => "Erholung",
            Technique => "Technik",
            Endurance => "Ausdauer",
            Finishing => "Abschluss",
            Defence => "Abwehr",
            Passing => "Passspiel",
            Sprint => "Sprints",
            Strength => "Kraft",
            WeakFoot => "Schw. Fuß",
            Transition => "Umschalten",
            Keeper => "Torwart",
            SetPieces => "Standards",
        }
    }
    pub fn exercise(self) -> &'static str {
        match self {
            Recovery => "Lockeres Auslaufen · mehr Erholung",
            Technique => "Ballannahme und Laufwege",
            Endurance => "Intervallläufe · weniger Ermüdung im Spiel",
            Finishing => "Abschluss aus dem Spiel und Kopfball",
            Defence => "Vier gegen drei · Schüsse unter Druck setzen",
            Passing => "4 gegen 4 + 2 · unter Druck lösen",
            Sprint => "Antritt und wiederholte Sprints",
            Strength => "Kraft und Sprünge · Luftduelle",
            WeakFoot => "Ballmitnahme mit dem schwächeren Fuß",
            Transition => "6 gegen 6 · Tiefenläufe und Flanken",
            Keeper => "Paraden, hohe Bälle und Spieleröffnung",
            SetPieces => "Ruhende Bälle und Einwürfe",
        }
    }
    fn cost(self) -> f32 {
        match self {
            Recovery => 0.,
            Technique | WeakFoot | SetPieces => 3.,
            Endurance | Sprint | Strength => 11.,
            Transition => 9.,
            _ => 6.,
        }
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Development {
    pub residual: f32,
    pub sharpness: f32,
    pub familiarity: f32,
    pub block: Option<BlockLoad>,
    pub attended: u8,
    pub focus: Option<Drill>,
    pub recent: [Option<Drill>; 2],
}
#[derive(Clone, Copy, Default, Serialize, Deserialize)]
pub struct BlockLoad {
    pub srpe: f32,
    pub meters: f32,
    pub fast: f32,
    pub peak_set: f32,
}
#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(default)]
pub struct Plan {
    pub duration: [usize; 2],
    pub intensity: [usize; 2],
    pub space: [usize; 2],
    pub groups: bool,
}
impl Default for Plan {
    fn default() -> Self {
        Self {
            duration: [1, 1],
            intensity: [1, 1],
            space: [1, 1],
            groups: true,
        }
    }
}
pub fn dates(days: usize) -> [usize; 2] {
    if days == 7 {
        [2, 4]
    } else {
        [1, days.saturating_sub(1).max(2)]
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "SavedWeek")]
pub struct Week(pub [Drill; 2]);

#[derive(Deserialize)]
#[serde(untagged)]
enum SavedWeek {
    Old(usize),
    Sessions([Drill; 2]),
}
impl TryFrom<SavedWeek> for Week {
    type Error = &'static str;
    fn try_from(value: SavedWeek) -> Result<Self, Self::Error> {
        match value {
            SavedWeek::Old(i) if i < 3 => Ok(Self([DRILLS[i]; 2])),
            SavedWeek::Old(_) => Err("Unbekanntes Training"),
            SavedWeek::Sessions(s) => Ok(Self(s)),
        }
    }
}
impl Week {
    pub fn title(self) -> String {
        format!("{}  +  {}", self.0[0].name(), self.0[1].name())
    }
}
impl Development {
    // Separate short-lived loss of running performance from residual strain.
    pub fn after_match(&mut self, stat: &Stat, travel: bool) -> f32 {
        let loss = (stat.start - stat.fit).max(0.);
        let short = (100. - stat.start - self.residual).max(0.) + loss * 0.8;
        self.residual +=
            loss * 0.2 + stat.motion.stops as f32 * 0.005 + if travel { 3. } else { 0. };
        short
    }
    pub fn recover_day(&mut self, short: &mut f32, endurance: f32) {
        *short *= 0.15;
        self.residual *= (0.75 - endurance * 0.0015).clamp(0.60, 0.74);
    }
}
impl Team {
    pub fn attends(&self, id: usize, session: usize) -> bool {
        self.pro
            || (self.blocks * 7 + id * 5 + session * 11 + self.players[id].name.len()) % 23
                >= if self.lights { 1 } else { 3 }
    }
    pub fn assignment(&self, id: usize, chosen: Drill, st: &Stat, days: usize) -> Drill {
        let player = &self.players[id];
        if let Some(personal) = player.dev.focus {
            return personal;
        }
        if !self.plan_settings.groups {
            return chosen;
        }
        if st.fit < 61. || (days <= 4 && st.seconds > 3900 && chosen.cost() > 5.) {
            return Recovery;
        }
        if player.role == "TW" {
            return if chosen == Recovery && st.seconds >= 1200 {
                Recovery
            } else {
                Keeper
            };
        }
        if st.seconds < 1200 && chosen == Recovery {
            return Transition;
        }
        chosen
    }
    pub fn train(&mut self, plan: Week, stats: &[Stat], days: usize, travel: bool) {
        self.training = plan;
        let settings = self.plan_settings;
        let dates = dates(days);
        let mut rehearsed = false;
        for (i, stat) in stats.iter().enumerate() {
            let drills: [Option<Drill>; 2] = std::array::from_fn(|j| {
                self.attends(i, j)
                    .then(|| self.assignment(i, plan.0[j], stat, days))
            });
            let player = &mut self.players[i];
            let dev = &mut player.dev;
            dev.recent = drills;
            dev.attended = 0;
            let mut block = BlockLoad::default();
            dev.sharpness = (dev.sharpness * 0.83 + stat.seconds as f32 / 270.).min(100.);
            dev.familiarity *= 0.96;
            let mut short = dev.after_match(stat, travel);
            for day in 1..=days {
                dev.recover_day(&mut short, player.profile.endurance);
                for (j, &date) in dates.iter().enumerate() {
                    if day != date {
                        continue;
                    }
                    let Some(drill) = drills[j] else {
                        continue;
                    };
                    dev.attended += 1;
                    if drill == Recovery {
                        short *= 0.62;
                        continue;
                    }
                    let intensity = [0.6, 1., 1.32][settings.intensity[j].min(2)];
                    let duration = [0.5, 1., 1.5][settings.duration[j].min(2)];
                    let game = matches!(drill, Passing | Defence | Transition);
                    let space = if game { settings.space[j].min(2) } else { 1 };
                    let session = crate::workload::Session {
                        pro: self.pro,
                        days_to_match: days - day,
                        minutes: 60. * duration,
                        intensity,
                        space,
                        drill,
                    };
                    let work = session.estimate(&player.role, &player.profile);
                    let quality = (1. - (short + dev.residual) * 0.012).clamp(0.25, 1.);
                    let internal = (work.srpe * (2. - quality)).min(session.minutes * 10.);
                    let strain = 0.5 * drill.cost() * intensity * duration
                        + internal / 100.
                        + work.meters / 2500.
                        + work.fast / 150.;
                    let dose = quality
                        * match drill {
                            Sprint => work.sprint_dose,
                            Endurance => duration * intensity,
                            _ => {
                                duration.sqrt()
                                    * intensity.min(1.1)
                                    * if self.coach { 1.18 } else { 1. }
                            }
                        };
                    player.profile.develop(drill, dose, space, self.pro);
                    block.srpe += internal;
                    block.meters += work.meters;
                    block.fast += work.fast;
                    block.peak_set = block.peak_set.max(work.peak_set);
                    if matches!(drill, Technique | Transition | Passing)
                        && self.runs.iter().any(Option::is_some)
                    {
                        dev.familiarity = (dev.familiarity + 10. * dose).min(100.);
                        rehearsed = true;
                    }
                    dev.sharpness = (dev.sharpness + 4. * dose).min(100.);
                    short += strain * 0.62;
                    dev.residual += strain * 0.38;
                }
            }
            dev.block = Some(block);
            player.fitness = (100. - short - dev.residual).clamp(25., 100.);
        }
        if rehearsed {
            self.practice =
                (self.practice + if plan.0.contains(&Technique) { 2 } else { 1 }).min(10);
        }
        self.blocks += 1;
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Report {
    #[serde(default)]
    pub people: Vec<crate::analysis::Performance>,
    #[serde(default)]
    pub tactic: usize,
    #[serde(default)]
    pub days: usize,
    #[serde(default)]
    pub europe: bool,
    pub round: usize,
    pub opponent: usize,
    pub home: bool,
    pub goals: [i32; 2],
    pub shots: [u32; 2],
    pub xg: [f32; 2],
    pub possession: f32,
    pub tired: usize,
    pub load: f32,
    pub prepared: Week,
}
impl Report {
    pub fn new(m: &Match, side: usize, round: usize, prepared: Week) -> Self {
        let order = [side, 1 - side];
        let players = &m.stats[side];
        // Count actual participants; late substitutes should not dilute a 90-minute workload.
        let minutes = players.iter().map(|p| p.seconds).sum::<u32>() as f32 / 60.;
        let drop = players
            .iter()
            .filter(|p| p.seconds > 0)
            .map(|p| p.start - p.fit)
            .sum::<f32>();
        use crate::analysis::{Kind, Performance};
        let mut people: Vec<_> = players
            .iter()
            .map(|p| Performance {
                seconds: p.seconds,
                sprints: p.motion.sprints,
                load: p.motion.load,
                lost: p.pressure_losses,
                readiness: p.start,
                ..Default::default()
            })
            .collect();
        for action in m.actions.iter().filter(|a| a.side == side) {
            let rec = &mut people[action.player];
            match action.kind {
                Kind::Receive => rec.received += 1,
                Kind::Exit => rec.exits += 1,
                Kind::Press => rec.pressed += 1,
                Kind::Chance => rec.shots += 1,
                _ => {}
            }
        }
        Self {
            people,
            tactic: m
                .spells
                .iter()
                .max_by_key(|s| s.duration)
                .map_or(1, |s| s.tactics.plan),
            days: 7,
            europe: false,
            round,
            opponent: m.ids[1 - side],
            home: side == 0,
            goals: order.map(|s| m.score[s]),
            shots: order.map(|s| m.shots[s]),
            xg: order.map(|s| m.xg[s]),
            possession: m.possession[side] as f32 * 100. / m.time.max(1) as f32,
            tired: players
                .iter()
                .filter(|p| p.seconds > 0 && p.fit < 65.)
                .count(),
            load: 90. * drop / minutes.max(1.),
            prepared,
        }
    }
    pub fn values(&self, metric: usize) -> [f32; 2] {
        match metric {
            0 => self.xg,
            1 => self.shots.map(|n| n as f32),
            2 => [self.possession, 100. - self.possession],
            _ => self.goals.map(|n| n as f32),
        }
    }
}

pub struct Advice {
    pub plan: Week,
    pub reasons: [String; 2],
    pub games: usize,
}
// Transparent game heuristics. The two most relevant, distinct exercises win.
// Possession is a share of time, never an estimate of pass completion.
pub fn recommend(reports: &[Report]) -> Option<Advice> {
    let last = reports.last()?;
    let days = if last.days == 0 { 7 } else { last.days };
    let recent: Vec<_> = reports
        .iter()
        .rev()
        .filter(|r| r.tactic == last.tactic && r.europe == last.europe)
        .take(4)
        .collect();
    let n = recent.len() as f32;
    let xg = recent.iter().map(|r| r.xg[0]).sum::<f32>();
    let conceded = recent.iter().map(|r| r.xg[1]).sum::<f32>() / n;
    let [received, lost, exits] =
        recent
            .iter()
            .flat_map(|r| &r.people)
            .fold([0u32; 3], |[a, b, c], p| {
                [
                    a + u32::from(p.received),
                    b + u32::from(p.lost),
                    c + u32::from(p.exits),
                ]
            });
    let shots = recent.iter().map(|r| r.shots[0]).sum::<u32>();
    let goals = recent.iter().map(|r| r.goals[0]).sum::<i32>();
    let fatigue = recent.iter().map(|r| r.load).sum::<f32>() / n;
    let mut choices = vec![];
    if days <= 4 || last.tired >= 3 {
        choices.push((
            Recovery,
            format!("{} Tage Pause · {} unter 65 % Fitness", days, last.tired),
        ));
    }
    if received >= 20 && lost * 100 > received * 32 {
        choices.push((
            Passing,
            format!("{lost}/{received} Verluste unter Druck · enges Feld"),
        ));
    }
    if conceded > 1.65 {
        choices.push((Defence, format!("Ø {conceded:.2} xG gegen uns")));
    }
    if n >= 3. && shots >= 30 && xg - goals as f32 > 1.5 * xg.sqrt() {
        choices.push((
            Finishing,
            format!("{goals} Tore aus {shots} Schüssen · {xg:.1} xG"),
        ));
    }
    if received >= 20 && exits * 100 < received * 18 {
        choices.push((
            Transition,
            format!("{exits}/{received} vorwärts gelöst · großes Feld"),
        ));
    }
    if xg / n < 1.2 {
        choices.push((
            Technique,
            format!("Ø {:.2} eigene xG · Laufwege üben", xg / n),
        ));
    }
    if fatigue > 28. && days > 4 && last.tired < 3 {
        choices.push((
            Endurance,
            format!("Ø {fatigue:.1} Fitnesspunkte Verlust / 90 Min."),
        ));
    }
    for (i, d) in last.prepared.0.into_iter().enumerate() {
        if days <= 4 && d.cost() > 5. {
            continue;
        }
        choices.push((
            d,
            format!("Einheit {} beibehalten · kein klarer Trend", i + 1),
        ));
    }
    choices.push((Technique, "Ballannahme und Laufwege festigen".into()));
    choices.push((WeakFoot, "Beidfüßigkeit erhalten".into()));
    let mut iter = choices.into_iter();
    let (a, first) = iter.next().unwrap();
    let (b, second) = iter.find(|(d, _)| *d != a).unwrap();
    Some(Advice {
        plan: Week([a, b]),
        reasons: [first, second],
        games: recent.len(),
    })
}
impl Game {
    pub fn week(&self) -> Week {
        self.planned.unwrap_or(self.teams[self.manager].training)
    }
    pub fn add_report(&mut self) {
        if self.live.time != 5400
            || self
                .reports
                .last()
                .is_some_and(|r| r.round == self.round_id())
        {
            return;
        }
        let mut report = Report::new(
            &self.live,
            self.side(),
            self.round_id(),
            self.teams[self.manager].training,
        );
        report.days = self.gap(self.manager);
        report.europe = self.continental();
        for (rec, p) in report
            .people
            .iter_mut()
            .zip(&self.teams[self.manager].players)
        {
            rec.skill = p.overall();
        }
        self.reports.push(report);
        if self.reports.len() > 5 {
            self.reports.remove(0);
        }
    }
}
