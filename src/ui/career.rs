use super::*;
use crate::europe::{COUNTRIES, name, stage};
pub fn show(c: &Canvas, a: &mut AppState) {
    c.txt(24., 104., "Karrieren", 26., INK, LEFT, true);
    c.txt(
        c.w - 22.,
        104.,
        "Eigener Spielstand je Startverein   ·   automatisches Speichern",
        14.,
        SUB,
        RIGHT,
        false,
    );
    c.fill([20., 143., 322., c.h - 165.], CARD, 12.);
    c.label(42., 177., "AMATEURFUSSBALL");
    c.txt(42., 218., "Region Heide", 24., INK, LEFT, true);
    c.txt(
        42.,
        251.,
        "Kreis- und Bezirksliga · 22 Spiele",
        15.,
        SUB,
        LEFT,
        false,
    );
    if c.btn([42., 283., 278., 40.], "Amateurkarriere öffnen", !c.pro) {
        a.switch(None);
        return;
    }
    c.line(42., 354., 320., 354., EDGE, 1.);
    c.label(42., 393., "PROFIFUSSBALL");
    for (i, line) in [
        "Sechs nationale erste Ligen",
        "18 Vereine · 34 Spieltage",
        "25 Spieler pro Kader",
        "Champions League",
        "36 Teams · acht Gegner",
        "Top 8 direkt im Achtelfinale",
        "Rang 9–24 in den Play-offs",
        "Hin- und Rückspiel bis zum Finale",
    ]
    .iter()
    .enumerate()
    {
        c.txt(
            42.,
            437. + i as f32 * 36.,
            line,
            15.,
            if i == 3 { LIME } else { INK },
            LEFT,
            i == 3,
        );
    }
    let w = c.w - 380.;
    c.fill([360., 143., w, c.h - 165.], CARD, 12.);
    if let Some(n) = c.group([378., 163., w - 36., 42.], &COUNTRIES, a.screen.nation) {
        a.screen.nation = n;
    }
    c.txt(382., 241., "Erste Liga", 21., INK, LEFT, true);
    c.txt(
        c.w - 43.,
        241.,
        "Grün · für die erste Champions League qualifiziert",
        14.,
        LIME,
        RIGHT,
        false,
    );
    let col = (w - 50.) / 2.;
    for i in 0..18 {
        let id = a.screen.nation * 18 + i;
        let x = 380. + (i % 2) as f32 * (col + 10.);
        let y = 274. + (i / 2) as f32 * 51.;
        let area = [x, y, col, 43.];
        let saved = a.career_path(Some(id)).exists();
        c.fill(area, if c.over(area) { EDGE } else { BAR }, 6.);
        c.fill([x, y, 4., 43.], if i < 6 { LIME } else { EDGE }, 2.);
        c.txt(x + 17., y + 22., name(id), 15., INK, LEFT, true);
        c.txt(
            x + col - 14.,
            y + 22.,
            if saved {
                "Fortsetzen  ›"
            } else {
                "Starten  ›"
            },
            14.,
            if saved { LIME } else { SUB },
            RIGHT,
            false,
        );
        if c.hit(area) {
            a.switch(Some(id));
            return;
        }
    }
}
pub fn europe(c: &Canvas, a: &mut AppState) {
    let g = &a.g;
    let e = g.europe.as_ref().unwrap();
    let w = (c.w - 490.) / 2.;
    let rows = e.standings();
    for col in 0..2 {
        let x = 20. + col as f32 * (w + 12.);
        c.fill([x, 141., w, c.h - 164.], CARD, 10.);
        for (dx, label) in [
            (16., "#"),
            (54., "LIGAPHASE"),
            (w - 133., "SP"),
            (w - 87., "+ / –"),
            (w - 43., "PKT"),
        ] {
            c.label(x + dx, 172., label);
        }
        for i in 0..18 {
            let rank = i + col * 18;
            let (id, v) = rows[rank];
            let y = 208. + i as f32 * 28.;
            let color = if rank < 8 {
                LIME
            } else if rank < 24 {
                BLUE
            } else {
                SUB
            };
            if id == g.manager {
                c.fill([x + 7., y - 13., w - 14., 26.], EDGE, 4.);
            }
            c.txt(x + 23., y, rank + 1, 14., color, MID, true);
            c.txt(
                x + 54.,
                y,
                name(id),
                14.,
                if id == g.manager { LIME } else { INK },
                LEFT,
                id == g.manager,
            );
            for (dx, val) in [(w - 125., v[0]), (w - 75., v[2]), (w - 32., v[3])] {
                c.txt(x + dx, y, val, 14., INK, MID, true);
            }
        }
        c.txt(
            x + 18.,
            727.,
            if col == 0 {
                "1–8    Direkt im Achtelfinale"
            } else {
                "9–24    Play-offs"
            },
            14.,
            if col == 0 { LIME } else { BLUE },
            LEFT,
            true,
        );
    }
    let x = c.w - 444.;
    c.fill([x, 141., 424., c.h - 164.], CARD, 10.);
    let k = &mut a.screen.euro_round;
    let last = e.results.len().clamp(7, 16);
    if c.btn([x + 16., 158., 34., 34.], "‹", false) {
        *k = (*k + last) % (last + 1);
    }
    if c.btn([x + 374., 158., 34., 34.], "›", false) {
        *k = (*k + 1) % (last + 1);
    }
    c.txt(x + 212., 175., stage(*k), 17., INK, MID, true);
    let results = e.results.get(*k);
    let pairs = results.map_or_else(|| e.pairs(*k), |rs| rs.iter().map(|r| r.ids).collect());
    for (i, ids) in pairs.iter().enumerate() {
        let y = 209. + i as f32 * 28.;
        for (j, &id) in ids.iter().enumerate() {
            let pen = e.shootouts.contains(&(*k, id));
            c.txt(
                x + if j == 0 { 168. } else { 256. },
                y,
                format!("{}{}", name(id), if pen { " *" } else { "" }),
                14.,
                if id == g.manager { LIME } else { INK },
                if j == 0 { RIGHT } else { LEFT },
                id == g.manager,
            );
        }
        c.txt(
            x + 212.,
            y,
            results.map_or("–".into(), |rs| {
                format!("{} : {}", rs[i].score[0], rs[i].score[1])
            }),
            14.,
            BLUE,
            MID,
            true,
        );
    }
    if e.results.len() == 17 {
        c.txt(
            x + 212.,
            678.,
            format!("Sieger  ·  {}", name(e.winners[0])),
            17.,
            LIME,
            MID,
            true,
        );
    }
    c.txt(
        x + 212.,
        728.,
        "* Sieger im Elfmeterschießen",
        13.,
        SUB,
        MID,
        false,
    );
}
