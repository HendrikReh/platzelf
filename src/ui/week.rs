//! "This week": the next match, at most three decisions and the news.
use super::*;
use crate::{market::Terms, week::Topic};

pub const RIGHT_W: f32 = 372.;

pub fn show(c: &Canvas, a: &mut AppState) {
    if let Some(offers) = a.g.dismissed.clone() {
        goodbye(c, a, &offers);
        return;
    }
    let left = c.w - RIGHT_W - 56.;
    c.txt(24., 103., tr!("week.title"), 26., INK, LEFT, true);
    c.txt(20. + left, 103., a.g.competition(), 15., SUB, RIGHT, false);
    overview(c, &a.g, left);
    let top = 206.;
    let bottom = c.h - 96.;
    let step = (bottom - top + 10.) / 3.;
    for i in 0..a.g.cards.len() {
        card(c, a, i, [20., top + step * i as f32, left, step - 10.]);
    }
    let used = a.g.cards.len();
    if used < 3 {
        let y = top + step * used as f32;
        let h = if used < 2 { step - 10. } else { bottom - y };
        check_up(c, &a.g, [20., y, left, h], used == 0);
    }
    if used < 2 {
        let y = top + step * (used + 1) as f32;
        let half = (left - 12.) / 2.;
        neighbours(c, &a.g, [20., y, half, bottom - y]);
        results(c, &a.g, [32. + half, y, half, bottom - y]);
    }
    assistant(c, a, [20., c.h - 82., left, 62.]);
    fixture(c, a, [c.w - RIGHT_W - 20., 78., RIGHT_W, 262.]);
    let x = c.w - RIGHT_W - 20.;
    dugout(c, &a.g, [x, 352., RIGHT_W, 126.]);
    news(c, &a.g, [x, 490., RIGHT_W, c.h - 510.]);
}
/// After the sack the career goes on somewhere smaller.
fn goodbye(c: &Canvas, a: &mut AppState, offers: &[usize]) {
    let old = a.g.manager;
    c.fill([20., 84., c.w - 40., 176.], CARD, 12.);
    c.fill([40., 104., 136., 136.], BAR, 10.);
    chair(c, old, [40., 104., 136., 136.]);
    c.txt(200., 124., tr!("sacked.title"), 28., INK, LEFT, true);
    c.para(
        [200., 150., c.w - 260., 90.],
        tr!("sacked.text", club = c.club(old)),
        16.,
        SUB,
        false,
    );
    c.txt(24., 294., tr!("sacked.offers"), 19., INK, LEFT, true);
    let w = (c.w - 40. - 24.) / 3.;
    let mut chosen = None;
    for (i, &id) in offers.iter().enumerate() {
        let x = 20. + i as f32 * (w + 12.);
        let g = &a.g;
        c.fill([x, 320., w, 320.], CARD, 12.);
        c.crest(x + w / 2., 382., 42., id);
        c.txt(x + w / 2., 448., c.club(id), 20., INK, MID, true);
        let league = g.division_of(id);
        let table = g.table(league);
        let place = table.iter().position(|&i| i == id).unwrap_or(0) + 1;
        c.txt(
            x + w / 2.,
            475.,
            crate::world::division_name(league),
            15.,
            SUB,
            MID,
            false,
        );
        for (k, (label, value)) in [
            (tr!("sacked.place"), tr!("aim.place_now", n = place)),
            (tr!("sacked.cash"), money(g.teams[id].money.into())),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 512. + k as f32 * 30.;
            c.txt(x + 24., y, label, 14., SUB, LEFT, false);
            c.txt(x + w - 24., y, value, 15., INK, RIGHT, true);
        }
        if c.btn([x + 22., 578., w - 44., 44.], tr!("sacked.join"), true) {
            chosen = Some(id);
        }
    }
    if let Some(id) = chosen {
        a.g.take_over(id);
        a.screen = Screen::new(&a.g);
        a.screen.fonts = true;
        a.dirty = true;
    }
}
fn overview(c: &Canvas, g: &Game, width: f32) {
    let t = g.club();
    let n = t.players.len() as f32;
    let morale = t.players.iter().map(|p| p.morale).sum::<f32>() / n;
    let fit = t.players.iter().map(|p| p.fitness).sum::<f32>() / n;
    let out = t.players.iter().filter(|p| !p.available()).count();
    let spare = g.board.wages() - t.weekly_wages();
    let trust = g.board.trust;
    let warn = |bad: bool| if bad { ORANGE } else { INK };
    let step = (width + 8.) / 6.;
    for (i, (label, value, color)) in [
        (
            tr!("week.morale"),
            mood(morale).to_string(),
            warn(morale < 45.),
        ),
        (tr!("week.fitness"), percent(fit.round()), warn(fit < 75.)),
        (
            tr!("week.out"),
            tr!("week.out_value", n = out, all = t.players.len()),
            warn(out > 4),
        ),
        (
            tr!("week.cash"),
            crate::text::brief(t.money.into()),
            warn(t.money < 0),
        ),
        (
            tr!("week.balance"),
            crate::text::brief(spare.into()),
            warn(spare < 0),
        ),
        (
            tr!("week.board"),
            patience(trust).to_string(),
            warn(trust < 35.),
        ),
    ]
    .into_iter()
    .enumerate()
    {
        c.tile(
            [20. + step * i as f32, 134., step - 8., 60.],
            label,
            value,
            color,
        );
    }
}
/// The board's trust in words.
pub fn patience(trust: f32) -> &'static str {
    tr!([
        "trust.lost",
        "trust.low",
        "trust.fair",
        "trust.good",
        "trust.full"
    ][((trust / 20.) as usize).min(4)])
}
pub fn mood(morale: f32) -> &'static str {
    tr!([
        "mood.awful",
        "mood.low",
        "mood.fair",
        "mood.good",
        "mood.great"
    ][((morale / 20.) as usize).min(4)])
}
fn card(c: &Canvas, a: &mut AppState, i: usize, [x, y, w, h]: Box2) {
    let g = &a.g;
    let card = &g.cards[i];
    let words = g.wording(card.topic);
    c.fill([x, y, w, h], CARD, 12.);
    let kit = crest::colors(g.manager)[0];
    let person = card.topic.player().and_then(|id| {
        g.player(id).map(|p| (p, kit)).or_else(|| {
            let c = g.candidates.iter().find(|c| c.player.id == id)?;
            let shirt = c.from.map_or(SUB, |club| crest::colors(club)[0]);
            Some((&c.player, shirt))
        })
    });
    let size = (h - 28.).min(118.);
    let picture = [x + 14., y + 14., size, size];
    c.fill(picture, BAR, 9.);
    if let Some((p, shirt)) = person {
        c.face(picture, p.face, p.nation, p.age, Outfit::Player(shirt));
    } else if let Topic::Story(scene) = card.topic {
        // Somebody from the past, or one of the many people around the club.
        let old = g.alumni.iter().find(|a| a.id == scene.player);
        let (seed, nation, age) = old.map_or((scene.story, 0, 44), |a| (a.face, a.nation, 40));
        let shirt = if old.is_some() { kit } else { SUB };
        c.face(picture, seed, nation, age, Outfit::Coach(shirt));
    } else if let Topic::Job { club } = card.topic {
        c.crest(x + 14. + size / 2., y + 14. + size / 2., size * 0.36, club);
    } else {
        chair(c, g.manager, picture);
    }
    let tx = x + size + 32.;
    let tw = w - size - 50.;
    c.txt(tx, y + 25., &words.title, 17., INK, LEFT, true);
    if let Some((p, _)) = person {
        let facts = tr!(
            "week.person",
            role = p.role.short(),
            age = p.age,
            rating = p.overall().round()
        );
        c.txt(x + w - 18., y + 25., facts, 13., SUB, RIGHT, false);
    }
    if let Some(outcome) = &card.outcome {
        if let crate::week::Outcome::Story(ending) = outcome {
            c.para([tx, y + 44., tw, h - 80.], outcome.text(), 14., INK, false);
            let mut left = tx;
            for (mark, good) in ending.marks() {
                let color = if good { LIME } else { ORANGE };
                let width = c.width(&mark, 13., true);
                if left + width > x + w - 16. {
                    break;
                }
                c.txt(left, y + h - 20., mark, 13., color, LEFT, true);
                left += width + 18.;
            }
        } else {
            c.para([tx, y + 48., tw, h - 60.], outcome.text(), 15., LIME, true);
        }
        return;
    }
    c.para([tx, y + 42., tw, h - 86.], &words.body, 14., SUB, false);
    let topic = card.topic;
    let n = words.options.len() as f32;
    let step = (tw + 8.) / n;
    let mut chosen = None;
    for (k, option) in words.options.iter().enumerate() {
        let b = [tx + step * k as f32, y + h - 43., step - 8., 32.];
        if c.btn(b, option, false) {
            chosen = Some(k);
        }
    }
    if let Some(k) = chosen {
        a.g.decide(i, k);
        a.dirty = true;
        if let (Topic::Tip { player }, 0) = (topic, k) {
            a.screen.page = tab::SQUAD;
            a.screen.squad_tab = 2;
            a.screen.candidate = Some(player);
        }
        if let (Topic::Job { .. }, 0) = (topic, k) {
            a.screen = Screen::new(&a.g);
            a.screen.fonts = true;
        }
        a.screen.selected = None;
    }
}
/// The head of the board looks the same for every club's whole history.
pub fn chair(c: &Canvas, club: usize, picture: Box2) {
    let seed = (club as u32).wrapping_mul(7919).wrapping_add(4242);
    let kit = crest::colors(club)[0];
    c.face(picture, seed, 0, 61, Outfit::Coach(kit));
}
/// Room without decisions shows who needs attention.
fn check_up(c: &Canvas, g: &Game, [x, y, w, h]: Box2, quiet: bool) {
    c.fill([x, y, w, h], CARD, 12.);
    let title = if quiet {
        tr!("week.quiet")
    } else {
        tr!("week.check")
    };
    c.txt(x + 20., y + 27., title, 17., INK, LEFT, true);
    let t = g.club();
    let mut rows: Vec<(String, String, C)> = vec![];
    for p in &t.players {
        if let Some(injury) = p.injury {
            rows.push((
                p.full_name(),
                tr!("week.injured", what = injury.name(), n = injury.weeks),
                RED,
            ));
        } else if p.ban > 0 {
            rows.push((
                p.full_name(),
                tr!("week.banned", n = p.ban).to_string(),
                RED,
            ));
        }
    }
    let mut tired: Vec<_> = t.players.iter().filter(|p| p.fitness < 72.).collect();
    tired.sort_by(|a, b| a.fitness.total_cmp(&b.fitness));
    for p in tired.iter().take(3) {
        rows.push((
            p.full_name(),
            tr!("week.tired", n = percent(p.fitness.round())),
            ORANGE,
        ));
    }
    let mut low: Vec<_> = t.players.iter().filter(|p| p.morale < 40.).collect();
    low.sort_by(|a, b| a.morale.total_cmp(&b.morale));
    for p in low.iter().take(3) {
        rows.push((
            p.full_name(),
            tr!("week.moody", mood = mood(p.morale)),
            ORANGE,
        ));
    }
    let ending = t
        .players
        .iter()
        .filter(|p| p.until <= g.year + 1 && !p.leaving);
    let count = ending.count();
    if count > 0 && g.day > 12 {
        rows.push((
            tr!("week.contracts").into(),
            tr!("week.contracts_value", n = count),
            SUB,
        ));
    }
    let mut stars: Vec<_> = t.players.iter().filter(|p| p.goals > 1).collect();
    stars.sort_by_key(|p| std::cmp::Reverse(p.goals));
    for p in stars.iter().take(3) {
        rows.push((p.full_name(), tr!("week.goals", n = p.goals), LIME));
    }
    if rows.is_empty() {
        c.para(
            [x + 20., y + 50., w - 40., h - 60.],
            tr!("week.all_well"),
            15.,
            SUB,
            false,
        );
        return;
    }
    let half = (w - 60.) / 2.;
    let lines = ((h - 62.) / 27.).floor().max(1.) as usize;
    for (i, (name, what, color)) in rows.iter().take(lines * 2).enumerate() {
        let left = x + 20. + (i / lines) as f32 * (half + 20.);
        let row = y + 62. + (i % lines) as f32 * 27.;
        c.txt(left, row, name, 14., INK, LEFT, true);
        c.txt(left + half, row, what, 13., *color, RIGHT, false);
    }
}
/// The part of the table that matters for the own club.
fn neighbours(c: &Canvas, g: &Game, [x, y, w, h]: Box2) {
    c.fill([x, y, w, h], CARD, 12.);
    c.txt(x + 20., y + 26., g.league_name(), 17., INK, LEFT, true);
    let table = g.table(g.league());
    let own = table.iter().position(|&id| id == g.manager).unwrap_or(0);
    let rows = (((h - 52.) / 27.) as usize).min(table.len());
    let first = own.saturating_sub(rows / 2).min(table.len() - rows);
    for (i, &id) in table.iter().enumerate().skip(first).take(rows) {
        let row = y + 62. + (i - first) as f32 * 27.;
        let t = &g.teams[id];
        let color = if id == g.manager { LIME } else { INK };
        if id == g.manager {
            c.fill([x + 10., row - 13., w - 20., 26.], EDGE, 5.);
        }
        c.txt(x + 30., row, i + 1, 13., SUB, MID, true);
        c.crest(x + 56., row, 9., id);
        c.txt(x + 74., row, c.club(id), 14., color, LEFT, id == g.manager);
        let games = t.wins + t.draws + t.losses;
        c.txt(x + w - 70., row, games, 13., SUB, RIGHT, false);
        c.txt(x + w - 22., row, t.points, 14., color, RIGHT, true);
    }
}
/// Results of the last matchday, or the fixtures of the first one.
fn results(c: &Canvas, g: &Game, [x, y, w, h]: Box2) {
    c.fill([x, y, w, h], CARD, 12.);
    let league = g.league();
    let played = g.history[league].len();
    let round = played.saturating_sub(1);
    let title = tr!("match.day_number", n = round + 1);
    c.txt(x + 20., y + 26., title, 17., INK, LEFT, true);
    let list = g.fixtures(league, round);
    // Our match comes first, then as many others as stay readable.
    let mut order: Vec<usize> = (0..list.len()).collect();
    order.sort_by_key(|&i| !list[i].contains(&g.manager));
    order.truncate(((h - 50.) / 19.) as usize);
    let step = ((h - 52.) / order.len() as f32).min(27.);
    for (k, i) in order.into_iter().enumerate() {
        let pair = &list[i];
        let row = y + 48. + (k as f32 + 0.5) * step;
        let score = g.history[league].get(round).map_or_else(
            || "–".to_string(),
            |r| format!("{} : {}", r[i].score[0], r[i].score[1]),
        );
        c.txt(x + w / 2., row, score, 14., INK, MID, true);
        for (s, &id) in pair.iter().enumerate() {
            c.txt(
                x + w / 2. + if s == 0 { -32. } else { 32. },
                row,
                c.club(id),
                13.,
                if id == g.manager { LIME } else { SUB },
                if s == 0 { RIGHT } else { LEFT },
                id == g.manager,
            );
        }
    }
}
/// The co-trainer explains, or tells what he takes care of this week.
fn assistant(c: &Canvas, a: &mut AppState, [x, y, w, h]: Box2) {
    c.fill([x, y, w, h], CARD, 12.);
    let kit = crest::colors(a.g.manager)[0];
    let picture = [x + 8., y + 5., h - 10., h - 10.];
    c.fill(picture, BAR, 8.);
    let seed = a.g.start.seed.wrapping_mul(31).wrapping_add(7);
    c.face(picture, seed, 0, 46, Outfit::Coach(kit));
    let tx = x + h + 12.;
    let hint = a.g.hint().filter(|_| a.desktop.prefs.hints);
    if let Some(hint) = hint {
        c.para(
            [tx, y + 11., w - h - 286., h - 12.],
            hint.text(),
            13.,
            INK,
            false,
        );
        if c.btn(
            [x + w - 258., y + 13., 112., 36.],
            tr!("week.understood"),
            true,
        ) {
            a.g.hints.push(hint);
            a.dirty = true;
        }
        if c.btn(
            [x + w - 138., y + 13., 126., 36.],
            tr!("week.no_hints"),
            false,
        ) {
            a.desktop.prefs.hints = false;
            a.remember();
        }
        return;
    }
    c.txt(
        tx,
        y + 21.,
        if a.g.assist {
            tr!("week.assistant_on")
        } else {
            tr!("week.assistant_off")
        },
        14.,
        INK,
        LEFT,
        true,
    );
    let week = a.g.week();
    c.txt(
        tx,
        y + 43.,
        tr!("week.training", plan = week.title()),
        13.,
        SUB,
        LEFT,
        false,
    );
    if c.btn([x + w - 258., y + 13., 112., 36.], tr!("week.plan"), false) {
        a.screen.page = tab::TRAINING;
    }
    if c.btn(
        [x + w - 138., y + 13., 126., 36.],
        if a.g.assist {
            tr!("week.self")
        } else {
            tr!("week.automatic")
        },
        false,
    ) {
        a.g.assist = !a.g.assist;
        a.g.planned = None;
        a.dirty = true;
    }
}
/// Results of a club's last matches in its league, newest last.
pub fn form(g: &Game, id: usize) -> Vec<i32> {
    let list: Vec<i32> = g.history[g.division_of(id)]
        .iter()
        .flatten()
        .filter_map(|r| {
            let s = r.ids.iter().position(|&i| i == id)?;
            Some((r.score[s] - r.score[1 - s]).signum())
        })
        .collect();
    list[list.len().saturating_sub(5)..].to_vec()
}
fn fixture(c: &Canvas, a: &mut AppState, [x, y, w, h]: Box2) {
    let g = &a.g;
    let m = &g.live;
    c.fill([x, y, w, h], CARD, 12.);
    let title = match m.time {
        0 if g.midweek && !g.continental() => tr!("week.cup"),
        0 if !g.midweek && g.derby(m.ids) => tr!("week.derby"),
        0 => tr!("week.next"),
        5400 => tr!("week.last"),
        _ => tr!("week.running"),
    };
    c.txt(x + w / 2., y + 24., title, 14., LIME, MID, true);
    for (s, &id) in m.ids.iter().enumerate() {
        let cx = x + if s == 0 { 88. } else { w - 88. };
        c.crest(cx, y + 78., 32., id);
        c.txt(
            cx,
            y + 129.,
            c.club(id),
            if c.club(id).len() > 17 { 13. } else { 15. },
            if id == g.manager { LIME } else { INK },
            MID,
            true,
        );
        let table = g.table(g.division_of(id));
        let place = table.iter().position(|&i| i == id).unwrap_or(0) + 1;
        c.txt(
            cx,
            y + 151.,
            tr!("week.place", n = place, points = g.teams[id].points),
            13.,
            SUB,
            MID,
            false,
        );
        let results = form(g, id);
        let count = results.len() as f32;
        for (k, r) in results.iter().enumerate() {
            c.dot(
                cx + (k as f32 - (count - 1.) / 2.) * 14.,
                y + 172.,
                4.5,
                [RED, SUB, LIME][(r + 1) as usize],
            );
        }
    }
    let middle = if m.time == 0 {
        tr!("week.versus").to_string()
    } else {
        format!("{} : {}", m.score[0], m.score[1])
    };
    c.txt(x + w / 2., y + 78., middle, 24., INK, MID, true);
    let button = [x + 18., y + h - 62., w - 36., 44.];
    if m.time == 5400 {
        if c.btn(button, tr!("week.to_report"), true) {
            a.screen.page = tab::MATCH;
        }
    } else if c.btn(button, tr!("week.to_match"), true) {
        a.screen.page = tab::MATCH;
    }
}
/// Who sits on the other bench and what happened last time.
fn dugout(c: &Canvas, g: &Game, [x, y, w, h]: Box2) {
    c.fill([x, y, w, h], CARD, 12.);
    let club = g.live.ids[1 - g.side()];
    let Some(coach) = g.coach_of(club) else {
        return;
    };
    let size = h - 24.;
    c.fill([x + 12., y + 12., size, size], BAR, 9.);
    bench_face(c, coach, [x + 12., y + 12., size, size]);
    let tx = x + size + 26.;
    c.txt(tx, y + 24., &coach.name, 15., INK, LEFT, true);
    if coach.rival {
        c.txt(
            x + w - 16.,
            y + 24.,
            tr!("rivals.tag"),
            12.,
            ORANGE,
            RIGHT,
            true,
        );
    }
    c.txt(tx, y + 45., coach.style.name(), 13., BLUE, LEFT, true);
    let [won, drawn, lost] = coach.duels;
    c.txt(
        x + w - 16.,
        y + 45.,
        format!("{won} / {drawn} / {lost}"),
        13.,
        SUB,
        RIGHT,
        false,
    );
    c.para(
        [tx, y + 60., w - size - 40., h - 64.],
        coach.memory(),
        13.,
        SUB,
        false,
    );
}
/// A coach wears the colours of his club.
pub fn bench_face(c: &Canvas, coach: &crate::rivals::Coach, area: Box2) {
    let kit = coach.club.map_or(EDGE, |id| crest::colors(id)[0]);
    c.face(
        area,
        coach.face,
        coach.nation,
        coach.age,
        Outfit::Coach(kit),
    );
}
fn news(c: &Canvas, g: &Game, [x, y, w, h]: Box2) {
    c.fill([x, y, w, h], CARD, 12.);
    c.txt(x + 18., y + 25., tr!("week.news"), 17., INK, LEFT, true);
    if g.news.is_empty() {
        c.txt(x + 18., y + 58., tr!("week.no_news"), 14., SUB, LEFT, false);
    }
    let mut top = y + 46.;
    for item in g.news.iter().rev() {
        let fresh = item.year == g.year && item.day + 1 >= g.day;
        let text = item.news.text();
        // Skip an entry that would be cut off, estimate generously.
        let lines = (text.chars().count() as f32 / 44.).ceil();
        if top + lines * 18. > y + h - 8. {
            break;
        }
        c.dot(x + 22., top + 9., 3., if fresh { LIME } else { EDGE });
        top += c.para(
            [x + 34., top, w - 52., y + h - top],
            text,
            14.,
            if fresh { INK } else { SUB },
            false,
        ) + 8.;
    }
}
/// A sensible first offer for the negotiation desk.
pub fn opening(wants: Terms) -> Terms {
    Terms {
        fee: crate::club::round_sum(wants.fee as f32 * 0.85),
        wage: crate::club::round_sum(wants.wage as f32 * 0.9).max(1),
        ..wants
    }
}
