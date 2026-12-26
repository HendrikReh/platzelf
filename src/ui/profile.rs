use super::*;
use crate::{restarts::EVENTS, training::Drill};

const KEYS: [&str; 32] = [
    "Dribbling",
    "Tackling",
    "Passspiel",
    "Linker Fuß",
    "Rechter Fuß",
    "Fitness",
    "Sprint",
    "Ausdauer",
    "Größe",
    "Gewicht",
    "Kopfball",
    "Freistoß",
    "Elfmeter",
    "Ecke",
    "Einwurf",
    "Erster Kontakt",
    "Abschluss",
    "Flanken",
    "Entscheidung",
    "Übersicht",
    "Antritt",
    "Agilität",
    "Sprintwiederholung",
    "Kraft",
    "Sprungkraft",
    "Antizipation",
    "Stellungsspiel",
    "Ruhe am Ball",
    "Reflexe",
    "Fangsicherheit",
    "Strafraum",
    "Eröffnung",
];

fn values(p: &Player, fit: f32) -> [f32; 32] {
    let s = &p.profile;
    [
        s.dribbling,
        s.tackling,
        s.passing,
        s.left_foot,
        s.right_foot,
        fit,
        s.sprint,
        s.endurance,
        s.height as f32,
        s.weight as f32,
        s.heading,
        s.free_kick,
        s.penalty,
        s.corner,
        s.throw_in,
        s.touch,
        s.finishing,
        s.crossing,
        s.decision,
        s.awareness,
        s.acceleration,
        s.agility,
        s.repeat,
        s.strength,
        s.jump,
        s.anticipation,
        s.positioning,
        s.composure,
        s.reflex,
        s.handling,
        s.command,
        s.distribution,
    ]
}
fn unit(key: usize) -> &'static str {
    match key {
        5 => " %",
        8 => " cm",
        9 => " kg",
        _ => "",
    }
}
fn drill(key: usize) -> Option<Drill> {
    use Drill::*;
    match key {
        0 | 15 | 19 => Some(Technique),
        3 | 4 => Some(WeakFoot),
        1 | 25 | 26 => Some(Defence),
        2 | 18 | 21 => Some(Passing),
        5 => Some(Recovery),
        6 | 20 | 22 => Some(Sprint),
        7 => Some(Endurance),
        10 | 16 | 27 => Some(Finishing),
        11..=14 => Some(SetPieces),
        17 => Some(Transition),
        23 | 24 => Some(Strength),
        28..=31 => Some(Keeper),
        _ => None,
    }
}
pub fn show(c: &Canvas, sc: &mut Screen, g: &Game) {
    let s = sc.roster;
    let m = &g.live;
    let t = &g.teams[m.ids[s]];
    let color = KIT[s];
    if let Some(i) = c.group(
        [385., 83., 339., 42.],
        &["Basis", "Leistung", "Belastung"],
        sc.detail,
    ) {
        sc.detail = i;
        if i < 2 {
            sc.attribute = i * 15;
        }
    }
    let rank = sc.attribute;
    let field: Vec<_> = t
        .players
        .iter()
        .zip(&m.stats[s])
        .map(|(p, st)| values(p, st.fit))
        .collect();
    let mut list: Vec<_> = (0..field.len()).collect();
    list.sort_by(|&a, &b| field[b][rank].total_cmp(&field[a][rank]));
    let mut picked = sc
        .selected
        .filter(|(side, _)| *side == s)
        .map_or(list[0], |(_, p)| p);
    c.fill([20., 141., 318., c.h - 161.], CARD, 12.);
    c.label(39., 166., "KADER");
    c.txt(
        319.,
        166.,
        format!("{}  ↓", KEYS[rank]),
        14.,
        color,
        RIGHT,
        true,
    );
    let step = (c.h - 215.) / field.len() as f32;
    for (j, &i) in list.iter().enumerate() {
        let y = 183. + (j as f32 + 0.5) * step;
        let b = [28., y - step / 2., 302., step - 1.];
        let hot = c.over(b);
        if hot && c.click {
            picked = i;
        }
        if picked == i || hot {
            c.fill(b, if picked == i { EDGE } else { BAR }, 6.);
        }
        let pl = &t.players[i];
        c.txt(
            48.,
            y,
            i + 1,
            13.,
            if m.line[s].contains(&i) { color } else { SUB },
            MID,
            true,
        );
        c.txt(
            71.,
            y,
            format!("{} {}", pl.first, pl.name),
            14.,
            INK,
            LEFT,
            picked == i,
        );
        c.txt(218., y, &pl.role, 12., SUB, LEFT, true);
        c.txt(
            318.,
            y,
            format!("{:.0}{}", field[i][rank], unit(rank)),
            14.,
            if picked == i { color } else { INK },
            RIGHT,
            true,
        );
    }
    sc.selected = Some((s, picked));
    let player = &t.players[picked];
    let stat = &m.stats[s][picked];
    let x = 356.;
    let w = c.w - x - 20.;
    c.fill([x, 141., w, 106.], CARD, 12.);
    let sx = x + 51.;
    c.poly(
        &[
            (sx - 19., 165.),
            (sx + 19., 165.),
            (sx + 19., 222.),
            (sx - 19., 222.),
        ],
        color,
    );
    for d in [-1., 1.] {
        c.poly(
            &[
                (sx + d * 15., 165.),
                (sx + d * 33., 177.),
                (sx + d * 27., 192.),
                (sx + d * 15., 188.),
            ],
            color,
        );
    }
    c.dot(sx, 163., 8., CARD);
    c.txt(sx, 195., picked + 1, 20., BG, MID, true);
    c.txt(
        x + 102.,
        178.,
        format!("{} {}", player.first, player.name),
        24.,
        INK,
        LEFT,
        true,
    );
    let status = if stat.sent {
        "Platzverweis".into()
    } else if let Some(slot) = m.line[s].iter().position(|&i| i == picked) {
        format!(
            "{} · Stärke {:.0}",
            ROLES[t.shape][slot],
            player.rating_at(t.shape, slot, stat.fit)
        )
    } else if stat.seconds > 0 {
        "Ausgewechselt".into()
    } else if player.ban > 0 {
        "Gesperrt".into()
    } else {
        "Bank".into()
    };
    c.txt(
        x + 102.,
        210.,
        format!("{}    /    {}", c.club(m.ids[s]), status),
        14.,
        SUB,
        LEFT,
        false,
    );
    for (i, (key, val)) in [
        ("GRÖSSE", format!("{} cm", player.profile.height)),
        ("GEWICHT", format!("{} kg", player.profile.weight)),
        ("FUSS", if player.left { "Links" } else { "Rechts" }.into()),
    ]
    .iter()
    .enumerate()
    {
        let left = x + w - 273. + 91. * i as f32;
        c.label(left, 179., key);
        c.txt(left, 207., val, 18., INK, LEFT, true);
    }
    c.fill([x, 263., w, 339.], CARD, 12.);
    let width = (w - 32.) / 3.;
    if sc.detail == 2 {
        let mv = &stat.motion;
        let dev = &player.dev;
        let meters = |m: f32| format!("{m:.0} m");
        let sprint = |m: f32| format!("{:.2} s", player.profile.sprint_time(m, stat.fit));
        for (i, (key, val)) in [
            (
                "Einsatz / ab 19,8 km/h",
                format!("{} min · {:.0} m", stat.seconds / 60, mv.fast_m),
            ),
            ("Laufdistanz", meters(stat.meters)),
            ("Höchsttempo", format!("{:.1} km/h", mv.peak * 3.6)),
            (
                "Sprints ab 25,2 km/h",
                format!("{} · {:.0} m", mv.sprints, mv.sprint_m),
            ),
            (
                "Antritte / Bremsungen",
                format!("{} / {}", mv.starts, mv.stops),
            ),
            ("Fitness", format!("{:.0} → {:.0} %", stat.start, stat.fit)),
            ("Restmüdigkeit vor Anpfiff", format!("{:.1}", dev.residual)),
            ("20 m · aktuell (Modell)", sprint(20.)),
            (
                "30–15 IFT (Modell)",
                format!("{:.1} km/h", player.profile.intermittent_speed()),
            ),
            ("Spielpraxis", format!("{:.0} %", dev.sharpness)),
            ("Laufwege", format!("{:.0} %", dev.familiarity)),
            ("Letztes Training", format!("{} von 2", dev.attended)),
            (
                "Trainingsdistanz",
                dev.block.map_or_else(|| "–".into(), |b| meters(b.meters)),
            ),
            (
                if t.pro {
                    "Training > 19 km/h"
                } else {
                    "Training ab 19,8 km/h"
                },
                dev.block.map_or_else(|| "–".into(), |b| meters(b.fast)),
            ),
            (
                "Training · sRPE",
                dev.block
                    .map_or_else(|| "–".into(), |b| format!("{:.0} AU", b.srpe)),
            ),
            if t.pro {
                (
                    "Sprintblock · 5 min",
                    dev.block
                        .filter(|b| b.peak_set > 0.)
                        .map_or_else(|| "–".into(), |b| meters(b.peak_set)),
                )
            } else {
                ("30 m · aktuell (Modell)", sprint(30.))
            },
            (
                "Strafraumkontrolle",
                format!("{:.0}", player.profile.command),
            ),
            (
                "Spieleröffnung",
                format!("{:.0}", player.profile.distribution),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let l = x + 22. + (i / 9) as f32 * w * 0.5;
            let y = 286. + (i % 9) as f32 * 36.;
            c.txt(l, y, key, 14., SUB, LEFT, false);
            c.txt(l + w * 0.5 - 46., y, val, 16., color, RIGHT, true);
            c.line(l, y + 16., l + w * 0.5 - 46., y + 16., EDGE, 1.);
        }
    } else {
        let labels = if sc.detail == 0 {
            ["TECHNIK", "KÖRPER", "KOPFBALL & STANDARDS"]
        } else {
            ["AM BALL", "ATHLETIK", "SPIELLESEN & TORWART"]
        };
        for (j, title) in labels.iter().enumerate() {
            let left = x + 16. + j as f32 * width;
            c.label(left + 10., 290., title);
            for row in 0..5 {
                let i = sc.detail * 15 + j * 5 + row;
                let y = 319. + row as f32 * 46.;
                let b = [left, y - 9., width - 6., 43.];
                let hot = c.over(b);
                if hot && c.click {
                    sc.attribute = i;
                }
                if i == rank || hot {
                    c.fill(b, if i == rank { EDGE } else { BAR }, 6.);
                }
                let v = field[picked][i];
                let avg = field.iter().map(|p| p[i]).sum::<f32>() / field.len() as f32;
                c.txt(left + 10., y + 4., KEYS[i], 14., INK, LEFT, false);
                c.txt(
                    left + width - 17.,
                    y + 4.,
                    format!("{v:.0}{}", unit(i)),
                    14.,
                    color,
                    RIGHT,
                    true,
                );
                let bw = width - 27.;
                let scale = match i {
                    8 => 210.,
                    9 => 110.,
                    _ => 100.,
                };
                c.fill([left + 10., y + 20., bw, 5.], BG, 2.);
                c.fill(
                    [left + 10., y + 20., bw * v / scale, 5.],
                    if i == 5 && v < 65. { ORANGE } else { color },
                    2.,
                );
                let mx = left + 10. + bw * avg / scale;
                c.line(mx, y + 18., mx, y + 27., INK, 1.7);
            }
        }
        c.line(x + 28., 551., x + 28., 564., INK, 2.);
        c.txt(
            x + 39.,
            558.,
            "Kaderschnitt     ·     Attribut anklicken, um den Kader zu sortieren.",
            13.,
            SUB,
            LEFT,
            false,
        );
        let tip = drill(rank).map_or("Körpermaße bleiben konstant.".into(), |d| {
            format!(
                "Training für {}    ·    {}    /    {}",
                KEYS[rank],
                d.name(),
                d.exercise()
            )
        });
        c.txt(x + 26., 582., tip, 13., color, LEFT, true);
    }
    let by = 618.;
    c.fill([x, by, w, c.h - by - 20.], CARD, 12.);
    c.txt(x + 22., by + 26., "Standards", 17., INK, LEFT, true);
    c.txt(
        x + w - 22.,
        by + 26.,
        "Automatische Auswahl aus der aktuellen Elf",
        13.,
        SUB,
        RIGHT,
        false,
    );
    for (i, &kind) in EVENTS[..4].iter().enumerate() {
        let slot = m.specialist(&g.teams, s, kind, None);
        let id = m.line[s][slot];
        let left = x + 22. + (w - 24.) / 4. * i as f32;
        let p = &t.players[id];
        c.txt(left, by + 64., kind.label(), 13., SUB, LEFT, false);
        c.txt(
            left,
            by + 90.,
            format!("#{}  {}", id + 1, p.name),
            16.,
            if id == picked { color } else { INK },
            LEFT,
            true,
        );
        c.txt(
            left,
            by + 112.,
            format!("Wert {:.0}", kind.rating(&p.profile)),
            13.,
            SUB,
            LEFT,
            false,
        );
    }
}
