use super::*;
use crate::training::{DRILLS, Report, recommend};

pub fn show(c: &Canvas, a: &mut AppState) {
    let split = c.w - 428.;
    if let Some(i) = c.group(
        [20., 82., 491., 40.],
        &["Analyse", "Gruppen", "Verlauf", "Entwicklung"],
        a.screen.training_tab,
    ) {
        a.screen.training_tab = i;
    }
    if c.btn([c.w - 198., 82., 177., 39.], "Zum Spieltag  ›", false) {
        a.screen.page = 0;
    }
    let days = a.g.gap(a.g.manager);
    let when = format!("{days} Tage bis zum Folgespiel");
    c.txt(c.w - 219., 101., when, 14., SUB, RIGHT, false);
    c.fill([20., 141., split - 38., 303.], CARD, 12.);
    c.fill([20., 460., split - 38., c.h - 480.], CARD, 12.);
    c.fill([split, 141., 408., 231.], CARD, 12.);
    c.fill([split, 388., 408., c.h - 408.], CARD, 12.);
    if a.screen.training_tab == 1 {
        groups(c, a, split, days);
    } else if a.screen.training_tab >= 2 {
        trend(c, a, split);
    } else if a.g.reports.is_empty() {
        first_game(c, a, split);
    } else {
        chart(c, &mut a.screen, &a.g.reports, a.g.manager, split);
    }
    let x = split + 20.;
    let mut week = a.g.week();
    c.txt(x, 170., "Trainerempfehlung", 19., INK, LEFT, true);
    if let Some(advice) = recommend(&a.g.reports) {
        c.txt(
            x + 368.,
            170.,
            if advice.games == 1 {
                "1 Spiel · vorläufig".into()
            } else {
                format!("{} vergleichbar", advice.games)
            },
            13.,
            SUB,
            RIGHT,
            false,
        );
        for (i, d) in advice.plan.0.iter().enumerate() {
            let y = 211. + i as f32 * 54.;
            c.fill([x, y - 9., 3., 36.], if i == 0 { LIME } else { BLUE }, 2.);
            c.txt(x + 14., y, d.name(), 16., INK, LEFT, true);
            c.txt(x + 14., y + 20., &advice.reasons[i], 14., SUB, LEFT, false);
        }
        let same = week == advice.plan;
        if c.btn(
            [x, 312., 368., 39.],
            if same {
                "Im Wochenplan"
            } else {
                "Beide Einheiten übernehmen"
            },
            !same,
        ) {
            week = advice.plan;
            let cfg = &mut a.g.teams[a.g.manager].plan_settings;
            cfg.groups = true;
            for (j, d) in week.0.iter().enumerate() {
                use crate::training::Drill::*;
                cfg.space[j] = match d {
                    Passing => 0,
                    Transition => 2,
                    _ => 1,
                };
                cfg.intensity[j] = usize::from(days > 4);
                cfg.duration[j] = usize::from(days > 4);
                a.screen.extra[j] = DRILLS[6..].contains(d);
            }
            a.dirty = true;
        }
    } else {
        c.txt(x, 217., "Nach dem ersten Abpfiff", 18., LIME, LEFT, true);
        for (i, text) in [
            "Der Trainer prüft Chancen, Ballbesitz und",
            "Belastung. Du entscheidest, welche beiden",
            "Einheiten deine Mannschaft trainiert.",
        ]
        .iter()
        .enumerate()
        {
            c.txt(x, 252. + i as f32 * 22., text, 15., SUB, LEFT, false);
        }
    }
    c.txt(x, 417., "Wochenplan", 20., INK, LEFT, true);
    let dates = crate::training::dates(days);
    c.txt(
        x + 368.,
        417.,
        if a.g.teams[a.g.manager].plan_settings.groups {
            "Gruppentraining"
        } else {
            "Teamtraining"
        },
        14.,
        LIME,
        RIGHT,
        true,
    );
    for (i, drill) in week.0.iter_mut().enumerate() {
        let y = 455. + i as f32 * 131.;
        let name = if a.g.teams[a.g.manager].pro {
            format!("TAG +{}", dates[i])
        } else {
            ["DIENSTAG", "DONNERSTAG"][i].into()
        };
        c.label(x, y, format!("{name}  ·  {}", drill.name()));
        if c.btn(
            [x + 257., y - 14., 110., 26.],
            if a.screen.extra[i] {
                "‹ Basis"
            } else {
                "Spezial ›"
            },
            false,
        ) {
            a.screen.extra[i] = !a.screen.extra[i];
        }
        let start = usize::from(a.screen.extra[i]) * 6;
        for (j, d) in DRILLS[start..start + 6].iter().enumerate() {
            let b = [
                x + 124. * (j % 3) as f32,
                y + 15. + (j / 3) as f32 * 35.,
                120.,
                31.,
            ];
            if c.btn(b, d.name(), *drill == *d) {
                *drill = *d;
            }
        }
        c.txt(x, y + 100., drill.exercise(), 14., SUB, LEFT, false);
    }
    if week != a.g.week() {
        a.g.planned = Some(week);
        a.dirty = true;
    }
    c.line(x, 711., x + 368., 711., EDGE, 1.);
    let footer = if days <= 4 {
        "Kurze Pause · Rotation und leichte Einheiten prüfen"
    } else if a.g.training_due {
        "Ausführung beim nächsten Spieltag."
    } else {
        "Plan bis zum nächsten Abpfiff anpassbar."
    };
    c.txt(x, 732., footer, 13., SUB, LEFT, false);
}

fn first_game(c: &Canvas, a: &AppState, split: f32) {
    let m = &a.g.live;
    let s = a.g.side();
    c.txt(
        42.,
        172.,
        if m.time == 0 {
            "Vor dem ersten Spiel"
        } else {
            "Zwischenstand"
        },
        19.,
        INK,
        LEFT,
        true,
    );
    c.txt(
        split - 41.,
        172.,
        format!("{}  ·  {}. Minute", c.club(m.ids[1 - s]), m.time / 60),
        14.,
        SUB,
        RIGHT,
        false,
    );
    for (j, (title, measure)) in [
        ("Erwartete Tore", m.xg),
        ("Schüsse", m.shots.map(|v| v as f32)),
        (
            "Ballbesitz",
            m.possession.map(|v| 100. * v as f32 / m.time.max(1) as f32),
        ),
        ("Fouls", m.fouls.map(|v| v as f32)),
    ]
    .iter()
    .enumerate()
    {
        let y = 221. + j as f32 * 54.;
        let label = |n: f32| match j {
            0 => format!("{n:.2}"),
            2 => format!("{n:.0} %"),
            _ => format!("{n:.0}"),
        };
        c.txt(42., y, label(measure[s]), 15., LIME, LEFT, true);
        c.txt(
            split - 42.,
            y,
            label(measure[1 - s]),
            15.,
            BLUE,
            RIGHT,
            true,
        );
        c.txt(split / 2., y, title, 14., INK, MID, false);
        let width = split - 84.;
        let left = width * measure[s] / (measure[0] + measure[1]).max(0.001);
        c.fill([42., y + 17., width, 5.], EDGE, 3.);
        if measure[0] + measure[1] > 0. {
            c.fill([42., y + 17., left, 5.], LIME, 3.);
            c.fill([42. + left, y + 17., width - left, 5.], BLUE, 3.);
        }
    }
    c.txt(42., 495., "Worauf achten?", 19., INK, LEFT, true);
    for (i, (hint, drill)) in [
        ("Wenige gute Chancen", "Technik und Laufwege"),
        ("Viele Chancen, wenige Tore", "Torabschluss"),
        ("Hohe gegnerische Torgefahr", "Abwehr unter Druck"),
        ("Müde Stammspieler", "Erholung einplanen"),
    ]
    .iter()
    .enumerate()
    {
        let y = 544. + i as f32 * 45.;
        c.txt(42., y, hint, 15., SUB, LEFT, false);
        c.txt(split - 42., y, drill, 15., INK, RIGHT, true);
        c.line(42., y + 20., split - 42., y + 20., EDGE, 1.);
    }
}
fn chart(c: &Canvas, sc: &mut Screen, reports: &[Report], club: usize, split: f32) {
    let width = split - 82.;
    let n = reports.len();
    let metric = sc.metric;
    c.txt(
        42.,
        174.,
        if n == 1 {
            "Letztes Spiel".into()
        } else {
            format!("Letzte {n} Spiele")
        },
        19.,
        INK,
        LEFT,
        true,
    );
    if let Some(j) = c.group(
        [split - 424., 156., 384., 36.],
        &["xG", "Schüsse", "Ballbesitz", "Tore"],
        metric,
    ) {
        sc.metric = j;
    }
    c.dot(47., 217., 5., LIME);
    c.txt(59., 217., c.club(club), 14., INK, LEFT, true);
    c.dot(235., 217., 5., BLUE);
    c.txt(247., 217., "Gegner", 14., SUB, LEFT, true);
    c.txt(
        split - 42.,
        217.,
        "Spiel für Details auswählen",
        13.,
        SUB,
        RIGHT,
        false,
    );
    let peak = if metric == 2 {
        100.
    } else {
        reports
            .iter()
            .flat_map(|r| r.values(metric))
            .fold(1., f32::max)
    };
    let step = width / n as f32;
    let selected = |sc: &Screen| {
        sc.selected_round
            .filter(|round| reports.iter().any(|r| r.round == *round))
            .unwrap_or(reports[n - 1].round)
    };
    for (i, r) in reports.iter().enumerate() {
        let cx = 42. + step * (i as f32 + 0.5);
        let hit = [cx - step / 2. + 2., 239., step - 4., 189.];
        let hover = c.over(hit);
        if hover && c.click {
            sc.selected_round = Some(r.round);
        }
        if selected(sc) == r.round || hover {
            c.fill(hit, BAR, 7.);
        }
    }
    for i in 0..=2 {
        let y = 373. - i as f32 * 49.;
        c.line(42., y, split - 40., y, EDGE, 1.);
    }
    for (i, r) in reports.iter().enumerate() {
        let cx = 42. + step * (i as f32 + 0.5);
        let bar = (step * 0.28).min(55.);
        for (j, v) in r.values(metric).into_iter().enumerate() {
            let x = cx + if j == 0 { -bar - 4. } else { 4. };
            let h = 98. * v / peak;
            let col = [LIME, BLUE][j];
            let label = match metric {
                0 => format!("{v:.2}"),
                2 => format!("{v:.0}%"),
                _ => format!("{v:.0}"),
            };
            if h > 0. {
                c.fill([x, 373. - h, bar, h], col, 3.);
            }
            c.txt(x + bar / 2., 359. - h, label, 12.5, col, MID, true);
        }
        let name = c.club(r.opponent).split_whitespace().last().unwrap();
        c.txt(cx, 392., name, 14., INK, MID, true);
        c.txt(
            cx,
            412.,
            format!(
                "{}   {} – {}",
                if r.home { "H" } else { "A" },
                r.goals[0],
                r.goals[1]
            ),
            13.,
            SUB,
            MID,
            false,
        );
    }
    let r = reports.iter().find(|r| r.round == selected(sc)).unwrap();
    c.txt(
        42.,
        491.,
        format!(
            "{}   ·   {}",
            if r.europe {
                "Champions League".into()
            } else if c.pro {
                "Liga".into()
            } else {
                format!("{}. Spieltag", r.round)
            },
            c.club(r.opponent)
        ),
        18.,
        INK,
        LEFT,
        true,
    );
    c.txt(
        split - 41.,
        491.,
        format!("Vorbereitung   {}", r.prepared.title()),
        13.,
        SUB,
        RIGHT,
        false,
    );
    c.label(42., 533., "KENNZAHL");
    c.txt(split - 268., 533., "SPIEL", 12., SUB, RIGHT, true);
    c.txt(
        split - 162.,
        533.,
        format!("Ø {n} {}", if n == 1 { "SPIEL" } else { "SPIELE" }),
        12.,
        SUB,
        RIGHT,
        true,
    );
    c.txt(split - 43., 533., "ÜBUNG", 12., SUB, RIGHT, true);
    let values = |r: &Report| {
        [
            r.xg[0],
            r.xg[1],
            r.possession,
            r.goals[0] as f32 - r.xg[0],
            r.load,
            r.tired as f32,
        ]
    };
    for (i, (title, drill)) in [
        ("Eigene xG", "Technik"),
        ("Gegnerische xG", "Abwehr"),
        ("Ballbesitz", "Taktik"),
        ("Tore minus xG", "Trend prüfen"),
        ("Fitnessverlust / 90 Min.", "Ausdauer"),
        ("Spieler unter 65 % Fitness", "Erholung"),
    ]
    .iter()
    .enumerate()
    {
        let y = 563. + i as f32 * 31.;
        let value = values(r)[i];
        let mean = reports.iter().map(|r| values(r)[i]).sum::<f32>() / n as f32;
        let format = |v: f32| match i {
            2 => format!("{v:.1} %"),
            3 => format!("{v:+.2}"),
            4 | 5 => format!("{v:.1}"),
            _ => format!("{v:.2}"),
        };
        c.line(42., y - 15., split - 42., y - 15., EDGE, 1.);
        c.txt(42., y, title, 14., INK, LEFT, false);
        c.txt(
            split - 268.,
            y,
            if i == 5 {
                r.tired.to_string()
            } else {
                format(value)
            },
            14.,
            INK,
            RIGHT,
            true,
        );
        c.txt(split - 162., y, format(mean), 14., SUB, RIGHT, false);
        c.txt(split - 43., y, drill, 14., BLUE, RIGHT, true);
    }
}

fn groups(c: &Canvas, a: &mut AppState, split: f32, days: usize) {
    let side = a.g.side();
    let week = a.g.week();
    let t = &mut a.g.teams[a.g.manager];
    let cfg = &mut t.plan_settings;
    c.txt(42., 172., "Trainingsgruppen", 19., INK, LEFT, true);
    if let Some(i) = c.group(
        [split - 356., 155., 314., 35.],
        &["Alle gleich", "Nach Belastung"],
        usize::from(cfg.groups),
    ) {
        cfg.groups = i == 1;
        a.dirty = true;
    }
    for j in 0..2 {
        let y = 220. + 64. * j as f32;
        c.label(40., y, format!("#{}", j + 1));
        if let Some(i) = c.group(
            [74., y - 17., 145., 34.],
            &["30′", "60′", "90′"],
            cfg.duration[j],
        ) {
            cfg.duration[j] = i;
            a.dirty = true;
        }
        if let Some(i) = c.group(
            [227., y - 17., 234., 34.],
            &["Leicht", "Normal", "Intensiv"],
            cfg.intensity[j],
        ) {
            cfg.intensity[j] = i;
            a.dirty = true;
        }
        if let Some(i) = c.group(
            [469., y - 17., split - 511., 34.],
            &["Eng", "Mittel", "Weit"],
            cfg.space[j],
        ) {
            cfg.space[j] = i;
            a.dirty = true;
        }
    }
    c.txt(
        42.,
        331.,
        "Feldgröße für Passspiel, Abwehr und Umschalten",
        14.,
        SUB,
        LEFT,
        false,
    );
    c.txt(
        42.,
        356.,
        "Eng · Ballmitnahme & Agilität     /     Weit · Sprint & Wiederholungen",
        14.,
        SUB,
        LEFT,
        false,
    );
    c.line(42., 382., split - 42., 382., EDGE, 1.);
    c.txt(
        42.,
        411.,
        if c.pro {
            "Fokus ersetzt beide Einheiten. Auto berücksichtigt Spielzeit und Erholung."
        } else {
            "Individueller Fokus ersetzt beide Einheiten. Ausfälle durch Arbeit sind markiert."
        },
        14.,
        INK,
        LEFT,
        false,
    );
    let start = a.screen.bench * 7;
    let pages = t.players.len().div_ceil(7);
    if c.btn([split - 152., 475., 30., 28.], "‹", false) {
        a.screen.bench = (a.screen.bench + pages - 1) % pages;
    }
    if c.btn([split - 72., 475., 30., 28.], "›", false) {
        a.screen.bench = (a.screen.bench + 1) % pages;
    }
    c.txt(
        split - 97.,
        489.,
        format!("{}/{}", start / 7 + 1, pages),
        13.,
        SUB,
        MID,
        true,
    );
    for (x, label) in [
        (42., "SPIELER"),
        (186., "FIT"),
        (235., "EINHEIT 1"),
        (352., "EINHEIT 2"),
        (474., "FOKUS"),
    ] {
        c.label(x, 489., label);
    }
    for i in start..(start + 7).min(t.players.len()) {
        let y = 527. + 34. * (i - start) as f32;
        let st = &a.g.live.stats[side][i];
        let pl = &t.players[i];
        c.txt(
            42.,
            y,
            format!("#{}  {}", i + 1, pl.name),
            14.,
            INK,
            LEFT,
            true,
        );
        c.txt(
            188.,
            y,
            format!("{:.0}", st.fit),
            14.,
            if st.fit < 65. { ORANGE } else { LIME },
            LEFT,
            true,
        );
        for j in 0..2 {
            let d = t.assignment(i, week.0[j], st, days);
            let here = t.attends(i, j);
            c.txt(
                235. + 117. * j as f32,
                y,
                if here { d.name() } else { "Arbeit" },
                14.,
                if here { INK } else { ORANGE },
                LEFT,
                false,
            );
        }
        let focus = pl.dev.focus;
        let index = focus
            .and_then(|d| DRILLS.iter().position(|v| *v == d))
            .map_or(0, |v| v + 1);
        let mut next = index;
        if c.btn([474., y - 14., 28., 28.], "‹", false) {
            next = (index + 12) % 13;
        }
        if c.btn([623., y - 14., 28., 28.], "›", false) {
            next = (index + 1) % 13;
        }
        c.txt(
            563.,
            y,
            focus.map_or("Auto", |d| d.name()),
            14.,
            if index == 0 { SUB } else { BLUE },
            MID,
            true,
        );
        if index != next {
            t.players[i].dev.focus = next.checked_sub(1).map(|k| DRILLS[k]);
            a.dirty = true;
        }
    }
}

fn trend(c: &Canvas, a: &mut AppState, split: f32) {
    let t = &a.g.teams[a.g.manager];
    let n = t.players.len();
    let id = &mut a.screen.trainee;
    if c.btn([42., 159., 36., 34.], "‹", false) {
        *id = (*id + n - 1) % n;
    }
    if c.btn([split - 78., 159., 36., 34.], "›", false) {
        *id = (*id + 1) % n;
    }
    let p = &t.players[*id];
    c.txt(
        split / 2.,
        176.,
        format!("#{}  {} {}   ·   {}", *id + 1, p.first, p.name, p.role),
        19.,
        INK,
        MID,
        true,
    );
    if a.screen.training_tab == 3 {
        development(c, &a.g, *id, split, &mut a.screen.ability);
        return;
    }
    let rows: Vec<_> =
        a.g.reports
            .iter()
            .filter_map(|r| r.people.get(*id).map(|v| (r, v)))
            .collect();
    if rows.is_empty() {
        c.txt(
            42.,
            234.,
            "Nach dem ersten Spiel erscheinen hier die Leistungsdaten.",
            15.,
            SUB,
            LEFT,
            false,
        );
        return;
    }
    c.label(42., 221., "FITNESS VOR ANPFIFF   /   EINSATZMINUTEN");
    let step = (split - 82.) / 5.;
    for (i, (r, v)) in rows.iter().enumerate() {
        let x = 42. + step * (i as f32 + 0.5);
        for (j, h) in [v.readiness, v.seconds as f32 / 60.].iter().enumerate() {
            let l = x - 34. + j as f32 * 36.;
            let color = [LIME, BLUE][j];
            c.fill([l, 367. - h, 31., *h], color, 3.);
            c.txt(l + 15., 354. - h, format!("{h:.0}"), 13., color, MID, true);
        }
        c.txt(x, 390., c.club(r.opponent), 13., INK, MID, false);
        c.txt(
            x,
            414.,
            format!("Stärke {:.2}", v.skill),
            13.,
            SUB,
            MID,
            false,
        );
    }
    c.txt(42., 492., "Aktionen pro Spiel", 18., INK, LEFT, true);
    let xs = [42., 190., 272., 358., 453., 546., 630.];
    for (x, h) in xs.into_iter().zip([
        "GEGNER", "SPRINT", "DRUCK", "VERLUST", "GELÖST", "GEWINN", "SCHUSS",
    ]) {
        c.label(x, 531., h);
    }
    for (i, (r, v)) in rows.iter().enumerate() {
        let y = 564. + i as f32 * 31.;
        c.txt(42., y, c.club(r.opponent), 14., INK, LEFT, false);
        for (x, count) in xs[1..]
            .iter()
            .zip([v.sprints, v.received, v.lost, v.exits, v.pressed, v.shots])
        {
            c.txt(*x, y, count, 14., BLUE, LEFT, true);
        }
    }
    c.txt(
        42.,
        731.,
        "Druck = bedrängte Annahmen   ·   Gelöst = Pass über 5 m nach vorn",
        13.,
        SUB,
        LEFT,
        false,
    );
}

fn development(c: &Canvas, g: &Game, id: usize, split: f32, metric: &mut usize) {
    use crate::analysis::Progress;
    let labels = [
        "Stärke",
        "Erster Kontakt",
        "Passspiel",
        "Abschluss",
        "Tackling",
        "Schwacher Fuß",
        "Sprint",
        "Ausdauer",
        "Kraft",
        "Entscheidung",
        "Stellungsspiel",
        "Paraden",
    ];
    let current = Progress::sample(&g.teams[g.manager].players[id]);
    let first = g.progress.first().map_or(current, |s| s.players[id]);
    let col = (split - 88.) / 2.;
    for i in 0..12 {
        let x = 42. + (i / 6) as f32 * (col + 8.);
        let y = 507. + (i % 6) as f32 * 40.;
        let area = [x, y - 17., col, 34.];
        if c.hit(area) {
            *metric = i;
        }
        if *metric == i || c.over(area) {
            c.fill(area, EDGE, 5.);
        }
        c.txt(x + 10., y, labels[i], 14., INK, LEFT, true);
        c.txt(
            x + col - 91.,
            y,
            format!("{:.2}", current[i]),
            14.,
            INK,
            RIGHT,
            false,
        );
        c.txt(
            x + col - 12.,
            y,
            format!("{:+.2}", current[i] - first[i]),
            14.,
            if current[i] > first[i] { LIME } else { SUB },
            RIGHT,
            true,
        );
    }
    let k = *metric;
    let series: Vec<_> = g
        .progress
        .iter()
        .map(|s| s.players[id][k])
        .chain([current[k]])
        .collect();
    let min = first[k].min(current[k]) - 0.05;
    let span = (current[k] - first[k]).abs().max(0.1) + 0.1;
    c.txt(42., 223., labels[k], 17., LIME, LEFT, true);
    c.txt(
        split - 42.,
        223.,
        format!("{} Trainingsblöcke  ·  Auswahl unten", series.len() - 1),
        14.,
        SUB,
        RIGHT,
        false,
    );
    for j in 0..3 {
        let y = 265. + j as f32 * 62.;
        c.line(97., y, split - 56., y, EDGE, 1.);
        c.txt(
            42.,
            y,
            format!("{:.2}", min + span * (1. - j as f32 / 2.)),
            13.,
            SUB,
            LEFT,
            false,
        );
    }
    let mut previous = None;
    for (j, v) in series.iter().enumerate() {
        let x = 97. + (split - 153.) * j as f32 / (series.len() - 1).max(1) as f32;
        let y = 389. - 124. * (v - min) / span;
        if let Some((px, py)) = previous {
            c.line(px, py, x, y, LIME, 2.);
        }
        c.dot(x, y, if j + 1 == series.len() { 4.5 } else { 2.3 }, LIME);
        previous = Some((x, y));
    }
    if let Some(s) = g.progress.first() {
        c.txt(
            97.,
            417.,
            format!("{} · Spiel {}", s.year, s.game),
            13.,
            SUB,
            LEFT,
            false,
        );
        c.txt(split - 56., 417., "Heute", 13., SUB, RIGHT, false);
    } else {
        c.txt(
            97.,
            417.,
            "Der Verlauf beginnt mit der ersten Trainingswoche.",
            13.,
            SUB,
            LEFT,
            false,
        );
    }
}
