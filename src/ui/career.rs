//! The three career slots, and the European competition.
use super::*;
use crate::europe::{name, stage};
use serde::Deserialize;

/// The few facts of another save file that its card shows.
#[derive(Clone, Deserialize)]
pub struct Peek {
    manager: usize,
    year: usize,
    start: crate::world::Start,
    divisions: Vec<Vec<usize>>,
    chronicle: Vec<crate::world::Chapter>,
    ended: Option<i32>,
}
fn peek(a: &AppState, slot: usize) -> Option<Peek> {
    if slot == a.slot() {
        let g = &a.g;
        return (!a.fresh).then(|| Peek {
            manager: g.manager,
            year: g.year,
            start: g.start,
            divisions: g.divisions.clone(),
            chronicle: g.chronicle.clone(),
            ended: g.ended,
        });
    }
    let bytes = std::fs::read(a.slot_path(slot)).ok()?;
    serde_json::from_slice(&bytes).ok()
}
pub fn show(c: &Canvas, a: &mut AppState) {
    c.txt(24., 104., tr!("career.title"), 26., INK, LEFT, true);
    c.txt(c.w - 22., 104., tr!("career.hint"), 14., SUB, RIGHT, false);
    if a.screen.peeks.is_none() {
        a.screen.peeks = Some(std::array::from_fn(|i| peek(a, i)));
    }
    let peeks = a.screen.peeks.clone().unwrap_or_default();
    let w = (c.w - 40. - 24.) / 3.;
    let mut open = None;
    let mut fresh = None;
    for (i, info) in peeks.iter().enumerate() {
        let x = 20. + i as f32 * (w + 12.);
        let here = i == a.slot();
        c.fill([x, 143., w, 420.], CARD, 12.);
        if here {
            c.fill([x, 143., w, 4.], LIME, 2.);
        }
        c.label(x + 22., 172., tr!("career.slot", n = i + 1));
        let Some(p) = info else {
            c.para(
                [x + 22., 206., w - 44., 90.],
                tr!("career.empty"),
                15.,
                SUB,
                false,
            );
            if c.btn([x + 22., 502., w - 44., 42.], tr!("career.new"), true) {
                fresh = Some(i);
            }
            continue;
        };
        c.crest(x + 62., 234., 36., p.manager);
        c.txt(x + 114., 220., name(p.manager), 19., INK, LEFT, true);
        let league = p
            .divisions
            .iter()
            .position(|d| d.contains(&p.manager))
            .unwrap_or(0);
        c.txt(
            x + 114.,
            247.,
            crate::world::division_name(league),
            14.,
            SUB,
            LEFT,
            false,
        );
        let titles = p
            .chronicle
            .iter()
            .filter(|c| c.outcome == crate::world::Outcome::Champion)
            .count();
        for (k, (label, value)) in [
            (tr!("career.season"), season(p.year)),
            (tr!("career.seasons"), (p.chronicle.len() + 1).to_string()),
            (tr!("career.titles"), titles.to_string()),
            (
                tr!("career.level"),
                tr!(["level.relaxed", "level.normal", "level.demanding"][p.start.level as usize])
                    .into(),
            ),
            (tr!("career.code"), crate::world::code(p.start.seed)),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 304. + k as f32 * 33.;
            c.txt(x + 22., y, label, 14., SUB, LEFT, false);
            c.txt(x + w - 22., y, value, 15., INK, RIGHT, true);
        }
        if here {
            let state = match p.ended {
                Some(score) => tr!("career.ended", n = score),
                None => tr!("career.current").into(),
            };
            c.txt(x + w / 2., 480., state, 14., LIME, MID, true);
        } else if c.btn([x + 22., 459., w - 44., 38.], tr!("career.open"), true) {
            open = Some(i);
        }
        let sure = a.screen.overwrite == Some(i);
        if c.btn(
            [x + 22., 507., w - 44., 38.],
            if sure {
                tr!("career.overwrite")
            } else {
                tr!("career.replace")
            },
            false,
        ) {
            if sure {
                fresh = Some(i);
            } else {
                a.screen.overwrite = Some(i);
            }
        }
    }
    c.fill([20., 579., c.w - 40., c.h - 599.], CARD, 12.);
    c.txt(42., 610., tr!("career.about"), 17., INK, LEFT, true);
    c.para(
        [42., 634., c.w - 360., 100.],
        tr!("career.about_text"),
        14.,
        SUB,
        false,
    );
    use crate::preferences::Page;
    let bx = c.w - 280.;
    if c.btn([bx, 604., 236., 44.], tr!("farewell.hall"), false) {
        a.menu(Page::Hall);
    }
    if !a.fresh && c.btn([bx, 660., 236., 44.], tr!("career.stop"), false) {
        a.menu(Page::Farewell);
    }
    if let Some(slot) = open {
        a.switch(slot);
    } else if let Some(slot) = fresh {
        a.switch(slot);
        a.screen.overwrite = None;
        a.menu(crate::preferences::Page::NewGame);
    }
}
pub fn europe(c: &Canvas, a: &mut AppState) {
    let g = &a.g;
    let e = &g.europe;
    let w = (c.w - 490.) / 2.;
    let rows = e.standings();
    for col in 0..2 {
        let x = 20. + col as f32 * (w + 12.);
        c.fill([x, 141., w, c.h - 164.], CARD, 10.);
        for (dx, label) in [
            (16., "#"),
            (54., tr!("europe.table")),
            (w - 133., tr!("europe.played")),
            (w - 87., tr!("europe.difference")),
            (w - 43., tr!("europe.points")),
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
                tr!("europe.direct")
            } else {
                tr!("europe.playoffs")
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
            tr!("europe.winner", club = name(e.winners[0])),
            17.,
            LIME,
            MID,
            true,
        );
    }
    c.txt(x + 212., 728., tr!("europe.shootout"), 13., SUB, MID, false);
}
