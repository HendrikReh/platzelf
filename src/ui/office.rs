use super::*;
pub fn squad(c: &Canvas, a: &mut AppState) {
    let sc = &mut a.screen;
    if let Some(i) = c.group(
        [21., 83., 350., 42.],
        &["Aufstellung", "Spielerprofile"],
        usize::from(sc.profiles),
    ) {
        sc.profiles = i == 1;
        if !sc.profiles {
            sc.selected = None;
        }
    }
    if let Some(i) = c.group(
        [c.w - 420., 84., 396., 40.],
        &a.g.live.ids.map(|i| c.club(i)),
        sc.roster,
    ) {
        sc.roster = i;
        sc.selected = None;
    }
    if sc.profiles {
        profile::show(c, sc, &a.g);
        return;
    }
    let m = &mut a.g.live;
    let my_side = usize::from(m.ids[1] == a.g.manager);
    let s = sc.roster;
    let t = &a.g.teams[m.ids[s]];
    let can = s == my_side && m.time < 5400;
    let width = c.w - 42.;
    c.fill([21., 142., width, c.h - 239.], CARD, 12.);
    let headers = [
        "Nr.", "Spieler", "Stamm", "Einsatz", "Fuß", "Stärke", "Start %", "Fit %", "km", "Tore",
        "Gelb", "Rot", "Sperre",
    ];
    let cols = [
        0.034, 0.07, 0.275, 0.35, 0.422, 0.487, 0.56, 0.63, 0.69, 0.75, 0.81, 0.87, 0.947,
    ];
    for (i, key) in headers.iter().enumerate() {
        let x = 21. + cols[i] * width;
        let align = if i == 1 { LEFT } else { MID };
        if c.hit([
            if i == 1 { x } else { x - 30. },
            144.,
            if i == 1 { 170. } else { 60. },
            38.,
        ]) {
            sc.reverse = sc.sort == i && !sc.reverse;
            sc.sort = i;
        }
        let arrow = if sc.sort == i {
            if sc.reverse { " ↓" } else { " ↑" }
        } else {
            ""
        };
        c.txt(
            x,
            164.,
            format!("{key}{arrow}"),
            13.,
            if sc.sort == i { LIME } else { SUB },
            align,
            true,
        );
    }
    let slot = |p| m.line[s].iter().position(|&n| n == p);
    let strength = |p: usize| {
        slot(p).map_or(t.players[p].overall(), |i| {
            t.players[p].rating_at(t.shape, i, m.stats[s][p].fit)
        })
    };
    let season = |n: u16, live: u16| n + if m.time < 5400 { live } else { 0 };
    let mut list: Vec<_> = (0..t.players.len()).collect();
    list.sort_by_key(|&i| {
        let p = &t.players[i];
        let st = &m.stats[s][i];
        match sc.sort {
            1 => p.name.clone(),
            2 => p.role.clone(),
            3 => slot(i).map_or("ZZ", |idx| ROLES[t.shape][idx]).to_string(),
            _ => format!(
                "{:08}",
                match sc.sort {
                    4 => p.left as u32,
                    5 => strength(i) as u32,
                    6 => st.start as u32,
                    7 => st.fit as u32,
                    8 => st.meters as u32,
                    9 => season(p.goals, st.goals) as u32,
                    10 => season(p.yellow, st.yellow) as u32,
                    11 => season(p.red, st.sent as u16) as u32,
                    12 => p.ban as u32,
                    _ => i as u32,
                }
            ),
        }
    });
    if sc.reverse {
        list.reverse()
    }
    let step = (c.h - 286.) / list.len() as f32;
    let mut change = None;
    for (row, i) in list.into_iter().enumerate() {
        let y = 183. + step * (row as f32 + 0.5);
        let b = [26., y - step / 2., width - 10., step - 1.];
        let hot = c.over(b);
        if sc.selected == Some((s, i)) || hot {
            c.fill(b, EDGE, 4.)
        } else if row % 2 == 0 {
            c.fill(b, BAR, 4.)
        }
        if hot && c.click {
            if let Some((_, p)) = sc.selected
                && can
                && p != i
                && (slot(p).is_some() || slot(i).is_some())
            {
                change = slot(i).map(|k| (k, p)).or_else(|| slot(p).map(|k| (k, i)));
                sc.selected = None;
            } else {
                sc.selected = if sc.selected == Some((s, i)) {
                    None
                } else {
                    Some((s, i))
                };
            }
        }
        let p = &t.players[i];
        let st = &m.stats[s][i];
        let deployed = slot(i).map_or(
            if st.sent {
                "Rot"
            } else if st.seconds > 0 {
                "Aus"
            } else {
                "Bank"
            },
            |idx| ROLES[t.shape][idx],
        );

        let data = [
            (i + 1).to_string(),
            format!("{} {}", p.first, p.name),
            p.role.clone(),
            deployed.into(),
            if p.left { "L" } else { "R" }.into(),
            format!("{:.0}", strength(i)),
            format!("{:.0}", st.start),
            format!("{:.0}", st.fit),
            format!("{:.1}", st.meters / 1000.),
            season(p.goals, st.goals).to_string(),
            season(p.yellow, st.yellow).to_string(),
            season(p.red, st.sent as u16).to_string(),
            p.ban.to_string(),
        ];
        for (j, val) in data.iter().enumerate() {
            let color = match j {
                0 | 3 if slot(i).is_some() => KIT[s],
                10 if val != "0" => ORANGE,
                11 | 12 if val != "0" => RED,
                7 if st.fit < 70. => ORANGE,
                2 | 4 | 6 => SUB,
                _ => INK,
            };
            c.txt(
                21. + cols[j] * width,
                y,
                val,
                14.,
                color,
                if j == 1 { LEFT } else { MID },
                j == 0 || j == 3,
            );
        }
    }
    if let Some((k, p)) = change
        && m.swap(s, k, p, &a.g.teams)
    {
        a.dirty = true;
    }
    if can
        && c.btn(
            [c.w - 695., 85., 248., 38.],
            if t.delegate {
                "Wechsel · Co-Trainer"
            } else {
                "Wechsel · Manuell"
            },
            t.delegate,
        )
    {
        a.g.teams[a.g.manager].delegate = !t.delegate;
        a.dirty = true;
    }
    let t = &a.g.teams[m.ids[s]];
    if can
        && m.time == 0
        && c.btn(
            [c.w - 224., c.h - 72., 202., 42.],
            "Beste Elf aufstellen",
            true,
        )
    {
        m.line[s] = t.lineup();
        sc.selected = None;
        a.dirty = true;
    }
    if let Some((_, p)) = sc.selected {
        let player = &t.players[p];
        c.txt(
            24.,
            c.h - 63.,
            format!(
                "{} {}   ·   {} Spiele   ·   Positionsstärke im {}",
                player.first, player.name, player.games, SHAPES[t.shape]
            ),
            15.,
            KIT[s],
            LEFT,
            true,
        );
        let profile = (0..11)
            .map(|slot| {
                format!(
                    "{} {:.0}",
                    ROLES[t.shape][slot],
                    player.rating_at(t.shape, slot, m.stats[s][p].fit)
                )
            })
            .collect::<Vec<_>>()
            .join("    ");
        c.txt(24., c.h - 38., profile, 14., INK, LEFT, false);
    } else {
        c.txt(
            24.,
            c.h - 60.,
            if can {
                "Spieler auswählen und mit einem zweiten Klick tauschen."
            } else {
                "Spieler auswählen, um seine Positionsstärken zu sehen."
            },
            15.,
            INK,
            LEFT,
            true,
        );
        c.txt(
            24.,
            c.h - 36.,
            if c.pro {"Tore in allen Wettbewerben · Karten und Sperren im aktuellen Wettbewerb"}else{"Fitness und Kilometer gelten für diese Partie. Tore und Karten zählen für die Saison."},
            14.,
            SUB,
            LEFT,
            false,
        );
    }
}
pub fn league(c: &Canvas, a: &mut AppState) {
    let sc = &mut a.screen;
    let g = &a.g;
    c.txt(24., 103., "Ligazentrale", 26., INK, LEFT, true);
    if c.pro {
        if let Some(i) = c.group(
            [238., 82., c.w - 258., 42.],
            &[
                "Deutschland",
                "England",
                "Spanien",
                "Italien",
                "Frankreich",
                "Portugal",
                "Champions L.",
            ],
            if sc.european { 6 } else { sc.div },
        ) {
            sc.european = i == 6;
            if !sc.european {
                sc.div = i;
            }
        }
        if sc.european {
            super::career::europe(c, a);
            return;
        }
    } else if let Some(i) = c.group([c.w - 430., 83., 409., 40.], &LEAGUES, sc.div) {
        sc.div = i;
    }
    let w = c.w - 469.;
    c.fill([21., 141., w, c.h - 164.], CARD, 12.);
    c.tabs(
        [39., 141., 306., 52.],
        &["Tabelle", "Torjäger"],
        &mut sc.tab,
    );
    let ystep = (c.h - 327.) / g.divisions[sc.div].len() as f32;
    if sc.tab == 0 {
        let cols = [0.047, 0.1, 0.39, 0.468, 0.54, 0.61, 0.718, 0.835, 0.94];
        for (j, label) in [
            "Pl.", "Verein", "Sp.", "S", "U", "N", "Tore", "Diff.", "Pkt.",
        ]
        .iter()
        .enumerate()
        {
            c.txt(
                21. + w * cols[j],
                222.,
                label,
                13.,
                SUB,
                if j == 1 { LEFT } else { MID },
                true,
            );
        }
        for (rank, id) in g.table(sc.div).into_iter().enumerate() {
            let y = 243. + ystep * (0.5 + rank as f32);
            let t = &g.teams[id];
            if id == g.manager {
                c.fill([31., y - ystep / 2., w - 20., ystep - 1.], EDGE, 5.)
            } else if rank % 2 == 0 {
                c.fill([31., y - ystep / 2., w - 20., ystep - 1.], BAR, 5.)
            }
            if (c.pro && rank < 6)
                || (!c.pro && ((rank < 2 && sc.div == 0) || (rank > 9 && sc.div == 1)))
            {
                c.fill(
                    [31., y - ystep / 2., 3., ystep - 1.],
                    if c.pro || sc.div == 0 { LIME } else { RED },
                    1.,
                )
            }
            let row = [
                (rank + 1).to_string(),
                c.club(id).to_string(),
                (t.wins + t.draws + t.losses).to_string(),
                t.wins.to_string(),
                t.draws.to_string(),
                t.losses.to_string(),
                format!("{} : {}", t.gf, t.ga),
                format!("{:+}", t.gf - t.ga),
                t.points.to_string(),
            ];
            for (j, value) in row.iter().enumerate() {
                c.txt(
                    21. + cols[j] * w,
                    y,
                    value,
                    15.,
                    if id == g.manager { LIME } else { INK },
                    if j == 1 { LEFT } else { MID },
                    j == 1 || j == 8,
                );
            }
        }
        c.txt(
            43.,
            c.h - 53.,
            if c.pro {
                "Top 6 · Champions League in der nächsten Saison"
            } else if sc.div == 0 {
                "Platz 1 und 2 steigen in die Bezirksliga auf."
            } else {
                "Platz 11 und 12 steigen in die Kreisliga ab."
            },
            14.,
            SUB,
            LEFT,
            false,
        );
    } else {
        let mut scorers = vec![];
        for &id in &g.divisions[sc.div] {
            for p in &g.teams[id].players {
                if p.goals > p.euro_goals {
                    scorers.push((id, p));
                }
            }
        }
        scorers.sort_by_key(|(_, p)| std::cmp::Reverse(p.goals - p.euro_goals));
        if scorers.is_empty() {
            c.txt(
                44.,
                234.,
                "Die Liste wird nach dem Abpfiff aktualisiert.",
                15.,
                SUB,
                LEFT,
                false,
            );
        }
        for (rank, (id, p)) in scorers.iter().take(12).enumerate() {
            let y = 232. + rank as f32 * ystep;
            c.txt(50., y, rank + 1, 15., SUB, LEFT, true);
            c.txt(
                95.,
                y,
                format!("{} {}", p.first, p.name),
                16.,
                INK,
                LEFT,
                true,
            );
            c.txt(w * 0.52, y, c.club(*id), 15., SUB, LEFT, false);
            c.txt(
                w - 8.,
                y,
                format!("{} Tore", p.goals - p.euro_goals),
                15.,
                LIME,
                RIGHT,
                true,
            );
            c.line(45., y + 18., w, y + 18., EDGE, 1.);
        }
    }
    let x = w + 39.;
    c.fill([x, 141., 409., c.h - 164.], CARD, 12.);
    if c.btn([x + 17., 159., 36., 36.], "‹", false) {
        sc.round = (sc.round + g.rounds() - 1) % g.rounds();
    }
    if c.btn([x + 356., 159., 36., 36.], "›", false) {
        sc.round = (sc.round + 1) % g.rounds();
    }
    c.txt(
        x + 204.,
        177.,
        format!("{}. Spieltag", sc.round + 1),
        17.,
        INK,
        MID,
        true,
    );
    let fixtures = g.fixtures(sc.round);
    let count = g.divisions[sc.div].len() / 2;
    for j in 0..count {
        let k = j + count * sc.div;
        let pair = fixtures[k];
        let y = 240. + j as f32 * (390. / count as f32);
        let score = g.history.get(sc.round).map_or_else(
            || "–".to_string(),
            |r| format!("{} : {}", r[k].score[0], r[k].score[1]),
        );
        c.txt(x + 204., y, score, 16., INK, MID, true);
        for (s, id) in pair.into_iter().enumerate() {
            c.txt(
                x + if s == 0 { 164. } else { 244. },
                y,
                c.club(id),
                15.,
                if id == g.manager { LIME } else { INK },
                if s == 0 { RIGHT } else { LEFT },
                id == g.manager,
            );
        }
        c.line(x + 18., y + 21., x + 391., y + 21., EDGE, 1.);
    }
    if c.btn(
        [x + 22., c.h - 86., 365., 42.],
        "Zum aktuellen Spieltag",
        false,
    ) {
        sc.round = g.day;
        sc.div = g.league();
    }
}
pub fn club(c: &Canvas, a: &mut AppState) {
    let g = &mut a.g;
    let rank = g
        .table(g.league())
        .iter()
        .position(|&id| id == g.manager)
        .unwrap()
        + 1;
    let league = g.league_name();
    let t = &mut g.teams[g.manager];
    c.txt(26., 105., c.club(g.manager), 26., INK, LEFT, true);
    c.txt(
        c.w - 26.,
        105.,
        format!("{}    /    Platz {}", league, rank),
        16.,
        SUB,
        RIGHT,
        true,
    );
    let w = (c.w - 60.) / 2.;
    let x = w + 60.;
    c.fill([20., 149., w, 463.], CARD, 12.);
    c.fill([w + 40., 149., w, 463.], CARD, 12.);
    c.label(42., 181., "VEREINSKASSE");
    c.txt(42., 225., format!("{} €", t.money), 36., LIME, LEFT, true);
    let cost = 420 + if t.debt > 0 { 250 } else { 0 } + 80 * t.lights as i32 + 160 * t.coach as i32;
    c.txt(
        42.,
        271.,
        if c.pro {
            "Je Spiel – 500.000 €   /   Europa + 350.000 €".into()
        } else {
            format!("Je Spieltag    + 280 € Sponsoring    /    – {cost} € Betrieb")
        },
        15.,
        INK,
        LEFT,
        false,
    );
    c.line(42., 300., w - 4., 300., EDGE, 1.);
    c.label(42., 334., "EINTRITT BEIM NÄCHSTEN HEIMSPIEL");
    if c.btn([42., 360., 44., 38.], "–", false) {
        t.price = (t.price - 1).max(3);
        a.dirty = true
    }
    c.txt(145., 379., format!("{} €", t.price), 20., INK, MID, true);
    if c.btn([203., 360., 44., 38.], "+", false) {
        t.price = (t.price + 1).min(if t.pro { 70 } else { 12 });
        a.dirty = true
    }
    c.txt(
        42.,
        425.,
        "Höhere Preise senken die Zuschauerzahl.",
        15.,
        SUB,
        LEFT,
        false,
    );
    c.label(42., 473., "GEPLANTE EINHEITEN");
    c.txt(
        42.,
        506.,
        g.planned.unwrap_or(t.training).title(),
        18.,
        INK,
        LEFT,
        true,
    );
    if c.btn(
        [42., 543., w - 44., 40.],
        "Analyse & Training öffnen",
        false,
    ) {
        a.screen.page = 4;
    }
    if c.pro {
        c.label(x, 181., "PROFIKADER   /   SPIELPLAN");
        let text = [
            format!(
                "25 Spieler · {} Torhüter",
                t.players.iter().filter(|p| p.role == "TW").count()
            ),
            "34 Spieltage · sechs Startplätze für Europa".into(),
            "Spieler mit hoher Restmüdigkeit rotieren häufiger.".into(),
            "Auswärts in Europa kostet die Rückreise Erholung.".into(),
            format!("Aktuell   ·   {}", g.competition()),
            format!("Zum Folgespiel   ·   {} Tage", g.gap(g.manager)),
        ];
        for (i, line) in text.iter().enumerate() {
            c.txt(
                x,
                231. + 49. * i as f32,
                line,
                16.,
                if i >= 4 { LIME } else { INK },
                LEFT,
                i == 0,
            );
        }
        if c.btn([x, 543., w - 44., 40.], "Champions League öffnen", true) {
            a.screen.page = 2;
            a.screen.european = true;
        }
        c.txt(25., 654., &g.report, 16., INK, LEFT, true);
        return;
    }
    c.label(x, 181., "VEREINSAUSBAU");
    for (i, (name, price, upkeep, desc, owned)) in [
        (
            "Flutlicht",
            6500,
            80,
            "Spätere Termine reduzieren Ausfälle durch Arbeit.",
            &mut t.lights,
        ),
        (
            "Co-Trainer",
            4200,
            160,
            "Persönliche Betreuung verbessert die Spielerentwicklung.",
            &mut t.coach,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 227. + i as f32 * 185.;
        c.txt(x, y, name, 22., INK, LEFT, true);
        c.txt(x, y + 34., desc, 15., SUB, LEFT, false);
        c.txt(
            x,
            y + 63.,
            format!("{price} € einmalig   ·   {upkeep} € je Spieltag"),
            14.,
            INK,
            LEFT,
            false,
        );
        if *owned {
            c.txt(x, y + 111., "Aktiv", 16., LIME, LEFT, true);
        } else if t.money < price {
            c.txt(x, y + 111., "Budget reicht nicht", 15., ORANGE, LEFT, true);
        } else if c.btn(
            [x, y + 90., 200., 39.],
            format!("Für {price} € kaufen"),
            true,
        ) {
            t.money -= price;
            *owned = true;
            a.dirty = true;
        }
    }
    let report = if g.report.is_empty() {
        "Nach dem 22. Spieltag kannst du den Verein wechseln."
    } else {
        &g.report
    };
    if t.debt == 0 {
        if c.btn(
            [w + 40., 634., w, 45.],
            "Darlehen  + 5.000 €     /     22 Raten à 250 €",
            false,
        ) {
            t.debt = 22;
            t.money += 5000;
            a.dirty = true;
        }
    } else {
        c.txt(
            x,
            654.,
            format!("Darlehen    ·    {} Raten à 250 € offen", t.debt),
            16.,
            ORANGE,
            LEFT,
            true,
        );
    }
    c.txt(25., 724., report, 16., INK, LEFT, true);
    c.txt(
        25.,
        654.,
        "Die Karriere wird auf diesem Mac automatisch gespeichert.",
        14.,
        SUB,
        LEFT,
        false,
    );
}
