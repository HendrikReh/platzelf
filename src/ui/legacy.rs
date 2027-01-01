//! The end of a career and the hall of fame.
use super::*;
use crate::{
    legacy::{Challenge, Plaque, Quest, rank},
    preferences::Page,
};

fn level(d: crate::world::Difficulty) -> &'static str {
    tr!(["level.relaxed", "level.normal", "level.demanding"][d as usize])
}
/// State of the voluntary challenge in one line.
pub fn quest(g: &Game) -> Option<(String, C)> {
    let name = g.start.challenge.name();
    (g.start.challenge != Challenge::None).then(|| match g.quest {
        Quest::Open => (tr!("quest.open", name = name), INK),
        Quest::Done(year) => (tr!("quest.done", name = name, year = year), LIME),
        Quest::Failed(_) => (tr!("quest.failed", name = name), ORANGE),
    })
}
/// The career in numbers, before the decision to stop and after it.
pub fn farewell(c: &Canvas, a: &mut AppState, [x, y, w, h]: Box2) {
    let g = &a.g;
    let score = g.ended.unwrap_or_else(|| g.legacy());
    c.crest(x + 42., y + 40., 34., g.manager);
    c.txt(x + 96., y + 24., rank(score), 24., LIME, LEFT, true);
    let first = g.stations.first().map_or(g.year, |s| s.since);
    let text = tr!(
        "farewell.span",
        from = first,
        to = g.year,
        n = g.chronicle.len()
    );
    c.txt(x + 96., y + 54., text, 15., SUB, LEFT, false);
    c.txt(x + w, y + 24., tr!("farewell.score"), 12., SUB, RIGHT, true);
    c.txt(x + w, y + 52., score, 32., INK, RIGHT, true);
    let half = (w - 24.) / 2.;
    c.label(x, y + 106., tr!("farewell.account"));
    let account = g.account();
    if account.is_empty() {
        c.para(
            [x, y + 122., half, 60.],
            tr!("farewell.nothing"),
            14.,
            SUB,
            false,
        );
    }
    for (i, e) in account.iter().take(14).enumerate() {
        let row = y + 130. + i as f32 * 24.;
        let label = format!("{} × {}", e.count, e.label);
        c.txt(x, row, label, 14., INK, LEFT, false);
        let color = if e.points < 0 { ORANGE } else { LIME };
        c.txt(x + half, row, e.points, 14., color, RIGHT, true);
    }
    let factor = crate::text::dec(g.start.level.weight(), 2);
    c.txt(
        x,
        y + h - 70.,
        tr!(
            "farewell.level",
            name = level(g.start.level),
            factor = factor
        ),
        13.,
        SUB,
        LEFT,
        false,
    );
    let rx = x + half + 24.;
    c.label(rx, y + 106., tr!("farewell.clubs"));
    let stations = &g.stations;
    for (i, s) in stations.iter().rev().take(5).enumerate() {
        let row = y + 130. + i as f32 * 24.;
        c.crest(rx + 9., row, 9., s.club);
        c.txt(rx + 26., row, c.club(s.club), 14., INK, LEFT, true);
        let years = format!("{}–{}", s.since, s.until.unwrap_or(g.year));
        c.txt(rx + half, row, years, 13., SUB, RIGHT, false);
    }
    c.label(rx, y + 268., tr!("farewell.people"));
    let mut people: Vec<(String, u32, u32)> = g
        .alumni
        .iter()
        .map(|p| (p.name.clone(), p.games, p.goals))
        .chain(g.club().players.iter().map(|p| {
            let (games, goals) = p.at_club(g.manager, true);
            (p.full_name(), games, goals)
        }))
        .filter(|p| p.1 > 0)
        .collect();
    people.sort_by_key(|p| std::cmp::Reverse(p.1 + p.2 * 2));
    for (i, (name, games, goals)) in people.iter().take(5).enumerate() {
        let row = y + 292. + i as f32 * 24.;
        c.txt(rx, row, name, 14., INK, LEFT, true);
        let text = tr!("farewell.person", games = games, goals = goals);
        c.txt(rx + half, row, text, 13., SUB, RIGHT, false);
    }
    if let Some((text, color)) = quest(g) {
        c.txt(rx, y + h - 70., text, 13., color, LEFT, true);
    }
    let left = [x, y + h - 46., half, 46.];
    let right = [rx, y + h - 46., half, 46.];
    if g.ended.is_some() {
        if c.btn(left, tr!("farewell.look_back"), false) {
            a.screen.page = tab::CLUB;
            a.screen.club_tab = 4;
            a.menu(Page::Play);
        }
        if c.btn(right, tr!("farewell.hall"), true) {
            a.menu(Page::Hall);
        }
    } else {
        if c.btn(left, tr!("farewell.keep"), true) {
            a.screen.parting = false;
            a.menu(Page::Play);
        }
        let sure = a.screen.parting;
        let label = if sure {
            tr!("farewell.sure")
        } else {
            tr!("farewell.stop")
        };
        if c.btn(right, label, false) {
            if sure {
                a.retire();
            }
            a.screen.parting = !sure;
        }
    }
}
/// What the week page shows once the career is over.
pub fn finale(c: &Canvas, a: &mut AppState) {
    let score = a.g.ended.unwrap_or(0);
    let (x, y, w) = (c.w * 0.5 - 330., 150., 660.);
    c.fill([x, y, w, 420.], CARD, 16.);
    c.crest(x + w / 2., y + 84., 46., a.g.manager);
    c.txt(x + w / 2., y + 166., rank(score), 30., LIME, MID, true);
    let text = tr!("finale.score", n = score);
    c.txt(x + w / 2., y + 204., text, 17., INK, MID, true);
    c.para(
        [x + 60., y + 236., w - 120., 70.],
        tr!("finale.text"),
        15.,
        SUB,
        false,
    );
    for (i, (label, page)) in [
        (tr!("finale.review"), Page::Farewell),
        (tr!("farewell.hall"), Page::Hall),
        (tr!("finale.again"), Page::NewGame),
    ]
    .into_iter()
    .enumerate()
    {
        let b = [x + 30. + i as f32 * 204., y + 340., 192., 46.];
        if c.btn(b, label, i == 2) {
            a.menu(page);
        }
    }
}
pub fn hall(c: &Canvas, hall: &[Plaque], [x, y, w, h]: Box2) {
    if hall.is_empty() {
        c.para([x, y + 10., w, 80.], tr!("hall.empty"), 16., SUB, false);
        return;
    }
    let total: i32 = hall.iter().map(|p| p.score).sum();
    c.txt(
        x + w,
        y + 8.,
        tr!("hall.total", n = hall.len(), sum = total),
        14.,
        LIME,
        RIGHT,
        true,
    );
    let rows = ((h - 30.) / 62.) as usize;
    for (i, p) in hall.iter().take(rows).enumerate() {
        let row = y + 30. + i as f32 * 62.;
        c.fill([x, row, w, 54.], BAR, 8.);
        c.txt(x + 26., row + 27., i + 1, 20., SUB, MID, true);
        for (k, &club) in p.clubs.iter().rev().take(3).enumerate() {
            c.crest(x + 70. + k as f32 * 34., row + 27., 14., club);
        }
        let tx = x + 178.;
        c.txt(tx, row + 18., rank(p.score), 16., INK, LEFT, true);
        let mut text = tr!(
            "hall.line",
            from = p.from,
            to = p.to,
            titles = p.titles,
            cups = p.cups,
            europe = p.europe
        );
        if p.challenge != Challenge::None && p.done {
            text += &tr!("hall.challenge", name = p.challenge.name());
        }
        c.txt(tx, row + 38., text, 13., SUB, LEFT, false);
        c.txt(x + w - 20., row + 18., p.score, 18., LIME, RIGHT, true);
        c.txt(
            x + w - 20.,
            row + 39.,
            level(p.level),
            12.,
            SUB,
            RIGHT,
            false,
        );
    }
}
