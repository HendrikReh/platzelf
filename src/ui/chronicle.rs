//! The memory of the career: seasons, records, great matches and former players.
use super::*;
use crate::{chronicle::MARKS, world::TIERS};

pub fn show(c: &Canvas, a: &mut AppState) {
    let sc = &mut a.screen;
    let names = crate::text::all([
        "history.seasons",
        "history.records",
        "history.greats",
        "history.people",
    ]);
    if let Some(i) = c.group([20., 141., 620., 36.], &names, sc.book) {
        sc.book = i;
        sc.book_page = 0;
    }
    let body = [20., 189., c.w - 40., c.h - 209.];
    match sc.book {
        0 => seasons(c, a, body),
        1 => records(c, &a.g, body),
        2 => greats(c, a, body),
        _ => people(c, a, body),
    }
}
/// Buttons to turn the page. Returns the first entry to show.
fn pages(c: &Canvas, sc: &mut Screen, count: usize, size: usize) -> usize {
    let last = count.saturating_sub(1) / size.max(1);
    sc.book_page = sc.book_page.min(last);
    if last > 0 {
        let x = c.w - 20.;
        c.txt(
            x - 62.,
            159.,
            format!("{} / {}", sc.book_page + 1, last + 1),
            14.,
            SUB,
            MID,
            true,
        );
        if c.btn([x - 138., 143., 36., 32.], "‹", false) {
            sc.book_page = sc.book_page.saturating_sub(1);
        }
        if c.btn([x - 36., 143., 36., 32.], "›", false) {
            sc.book_page = (sc.book_page + 1).min(last);
        }
    }
    sc.book_page * size
}
fn seasons(c: &Canvas, a: &mut AppState, [x, y, width, h]: Box2) {
    use crate::world::Outcome;
    let w = 640.;
    c.fill([x, y, w, h], CARD, 12.);
    let cols = [42., 122., 296., 440., 492., 540.];
    for (x, label) in cols.iter().zip([
        tr!("history.season"),
        tr!("league.club"),
        tr!("nav.league"),
        tr!("league.place"),
        tr!("league.points"),
        tr!("history.scorer"),
    ]) {
        c.label(*x, y + 24., label);
    }
    let rows = ((h - 56.) / 29.) as usize;
    let count = a.g.chronicle.len();
    let first = pages(c, &mut a.screen, count, rows);
    if count == 0 {
        c.para(
            [42., y + 50., w - 44., 60.],
            tr!("history.empty"),
            15.,
            SUB,
            false,
        );
    }
    let chosen = a
        .screen
        .chapter
        .filter(|&i| i < count)
        .or(count.checked_sub(1));
    for i in first..(first + rows).min(count) {
        let index = count - 1 - i;
        let ch = &a.g.chronicle[index];
        let row = y + 56. + (i - first) as f32 * 29.;
        let b = [x + 8., row - 14., w - 16., 28.];
        if chosen == Some(index) || c.over(b) {
            c.fill(b, EDGE, 4.);
        } else if (i - first).is_multiple_of(2) {
            c.fill(b, BAR, 4.);
        }
        let color = match ch.outcome {
            Outcome::Champion | Outcome::Promoted => LIME,
            Outcome::Relegated => RED,
            Outcome::Stayed => INK,
        };
        c.txt(cols[0], row, season(ch.year), 13., SUB, LEFT, false);
        c.crest(cols[1] + 8., row, 9., ch.club);
        c.txt(cols[1] + 24., row, c.club(ch.club), 13., INK, LEFT, true);
        let league = crate::world::division_name(ch.division);
        c.txt(cols[2], row, league, 13., SUB, LEFT, false);
        c.txt(cols[3] + 12., row, ch.place, 14., color, MID, true);
        c.txt(cols[4] + 14., row, ch.points, 13., INK, MID, false);
        if let Some((name, goals)) = &ch.scorer {
            let last = name.rsplit(' ').next().unwrap_or(name);
            let text = format!("{last} {goals}");
            c.txt(cols[5], row, text, 13., SUB, LEFT, false);
        }
        if c.hit(b) {
            a.screen.chapter = Some(index);
        }
    }
    let rx = x + w + 12.;
    let rw = x + width - rx;
    c.fill([rx, y, rw, h], CARD, 12.);
    if let Some((text, color)) = legacy::quest(&a.g) {
        let line = y + h - 52.;
        c.line(rx + 22., line, rx + rw - 22., line, EDGE, 1.);
        c.txt(rx + 22., line + 26., text, 14., color, LEFT, true);
    }
    let title = tr!("history.champions");
    c.txt(rx + 22., y + 30., title, 18., INK, LEFT, true);
    let Some(ch) = chosen.map(|i| &a.g.chronicle[i]) else {
        c.para(
            [rx + 22., y + 59., rw - 44., 60.],
            tr!("history.no_champions"),
            14.,
            SUB,
            false,
        );
        return;
    };
    c.txt(
        rx + rw - 22.,
        y + 30.,
        season(ch.year),
        13.,
        SUB,
        RIGHT,
        true,
    );
    let mut line = y + 66.;
    let mut winner = |label: &str, id: usize, color: C| {
        c.txt(rx + 22., line, label, 14., color, LEFT, color != SUB);
        c.crest(rx + 214., line, 9., id);
        let name = if id == ch.club { LIME } else { INK };
        c.txt(rx + 232., line, c.club(id), 14., name, LEFT, true);
        line += 27.;
    };
    for (d, &id) in ch.champions.iter().enumerate().take(TIERS).rev() {
        winner(crate::world::division_name(d), id, SUB);
    }
    for (d, &id) in ch.champions.iter().enumerate().skip(TIERS) {
        winner(crate::world::division_name(d), id, SUB);
    }
    if let Some(id) = ch.cup {
        winner(tr!("competition.cup"), id, ORANGE);
    }
    if let Some(id) = ch.europe {
        winner(tr!("competition.europe_short"), id, BLUE);
    }
}
fn records(c: &Canvas, g: &Game, [x, y, width, h]: Box2) {
    let gap = 12.;
    let w = (width - 2. * gap) / 3.;
    let tall = (h - 3. * gap) / 4.;
    for (i, mark) in MARKS.into_iter().enumerate() {
        let bx = x + (i % 3) as f32 * (w + gap);
        let by = y + (i / 3) as f32 * (tall + gap);
        c.fill([bx, by, w, tall], CARD, 12.);
        c.label(bx + 20., by + 24., mark.name());
        let Some(r) = g.memory.record(mark) else {
            c.txt(bx + 20., by + 56., "–", 24., SUB, LEFT, true);
            continue;
        };
        c.txt(bx + 20., by + 55., r.value(), 24., LIME, LEFT, true);
        c.txt(
            bx + w - 20.,
            by + 24.,
            season(r.year),
            13.,
            SUB,
            RIGHT,
            false,
        );
        c.txt(bx + 20., by + 86., r.about(), 14., INK, LEFT, true);
        c.crest(bx + 28., by + 110., 8., r.club);
        c.txt(bx + 44., by + 110., c.club(r.club), 13., SUB, LEFT, false);
    }
    // The last place belongs to the run that is still going on.
    let bx = x + 2. * (w + gap);
    let by = y + 3. * (tall + gap);
    c.fill([bx, by, w, tall], BAR, 12.);
    c.label(bx + 20., by + 24., tr!("record.now"));
    let now = tr!("record.matches", n = g.memory.streak);
    c.txt(bx + 20., by + 55., now, 24., INK, LEFT, true);
    c.txt(
        bx + 20.,
        by + 86.,
        tr!("record.unbeaten"),
        14.,
        SUB,
        LEFT,
        false,
    );
}
fn greats(c: &Canvas, a: &mut AppState, [x, y, w, h]: Box2) {
    c.fill([x, y, w, h], CARD, 12.);
    let count = a.g.memory.greats.len();
    if count == 0 {
        c.para(
            [x + 22., y + 24., w - 44., 60.],
            tr!("history.no_greats"),
            15.,
            SUB,
            false,
        );
        return;
    }
    let rows = ((h - 20.) / 52.) as usize;
    let first = pages(c, &mut a.screen, count, rows);
    for (i, m) in
        a.g.memory
            .greats
            .iter()
            .rev()
            .skip(first)
            .take(rows)
            .enumerate()
    {
        let row = y + 36. + i as f32 * 52.;
        if i % 2 == 0 {
            c.fill([x + 8., row - 25., w - 16., 50.], BAR, 6.);
        }
        c.txt(x + 24., row - 9., season(m.year), 13., INK, LEFT, true);
        c.txt(x + 24., row + 10., m.stage.text(), 12., SUB, LEFT, false);
        let mid = x + 440.;
        let score = format!("{} : {}", m.score[0], m.score[1]);
        c.txt(mid, row, score, 18., INK, MID, true);
        for (s, &id) in m.ids.iter().enumerate() {
            let side = if s == 0 { -1. } else { 1. };
            c.crest(mid + side * 54., row, 11., id);
            let color = if id == m.club { LIME } else { INK };
            let align = if s == 0 { RIGHT } else { LEFT };
            c.txt(mid + side * 74., row, c.club(id), 14., color, align, true);
        }
        let right = x + 700.;
        c.txt(right, row - 9., m.title(), 14., INK, LEFT, true);
        let crowd = crate::text::whole(m.crowd.into());
        let detail = match &m.hero {
            Some((name, n)) => tr!("great.hero", name = name, n = n, crowd = crowd),
            None => tr!("great.crowd", crowd = crowd),
        };
        c.txt(right, row + 10., detail, 12., SUB, LEFT, false);
    }
}
fn people(c: &Canvas, a: &mut AppState, [x, y, width, h]: Box2) {
    if a.g.alumni.is_empty() {
        c.fill([x, y, width, h], CARD, 12.);
        c.para(
            [x + 22., y + 24., width - 44., 60.],
            tr!("history.no_legends"),
            15.,
            SUB,
            false,
        );
        return;
    }
    let mut people: Vec<_> = a.g.alumni.iter().collect();
    people.sort_by_key(|p| std::cmp::Reverse(p.games + p.goals * 2));
    let gap = 10.;
    let w = (width - gap) / 2.;
    let tall = 84.;
    let rows = ((h + gap) / (tall + gap)) as usize;
    let first = pages(c, &mut a.screen, people.len(), rows * 2);
    for (i, p) in people.into_iter().skip(first).take(rows * 2).enumerate() {
        let bx = x + (i % 2) as f32 * (w + gap);
        let by = y + (i / 2) as f32 * (tall + gap);
        c.fill([bx, by, w, tall], CARD, 10.);
        let picture = [bx + 10., by + 10., 64., 64.];
        c.fill(picture, BAR, 8.);
        let kit = crest::colors(p.club)[0];
        let age = if p.retired.is_some() { 42 } else { 30 };
        let outfit = if p.coach.is_some() {
            Outfit::Coach(kit)
        } else {
            Outfit::Player(kit)
        };
        c.face(picture, p.face, p.nation, age, outfit);
        let tx = bx + 90.;
        c.txt(tx, by + 21., &p.name, 15., INK, LEFT, true);
        c.crest(bx + w - 24., by + 21., 9., p.club);
        c.txt(
            tx,
            by + 43.,
            tr!(
                "history.legend",
                role = p.role.short(),
                games = p.games,
                goals = p.goals,
                from = p.since,
                to = p.until
            ),
            13.,
            SUB,
            LEFT,
            false,
        );
        c.txt(tx, by + 64., a.g.whereabouts(p), 13., LIME, LEFT, false);
    }
}
