//! What the board expects, how patient it is and what the football world thinks.
use super::*;
use crate::board::{AIMS, Trouble};

fn meter(c: &Canvas, [x, y, w]: [f32; 3], value: f32, mark: Option<f32>, color: C) {
    c.fill([x, y, w, 12.], BG, 6.);
    c.fill([x, y, (w * value / 100.).max(12.), 12.], color, 6.);
    if let Some(mark) = mark {
        let at = x + w * mark / 100.;
        c.line(at, y - 5., at, y + 17., RED, 2.);
    }
}
pub fn show(c: &Canvas, a: &mut AppState) {
    let w = (c.w - 52.) / 2.;
    let x = 32. + w;
    let g = &a.g;
    let b = &g.board;
    // Targets
    c.fill([20., 141., w, 262.], CARD, 12.);
    c.label(42., 171., tr!("board.target"));
    c.txt(
        42.,
        204.,
        g.place_text(b.place()),
        24.,
        if b.agreed { LIME } else { ORANGE },
        LEFT,
        true,
    );
    let now = tr!("aim.place_now", n = g.standing_order());
    c.txt(w - 2., 204., now, 17., INK, RIGHT, true);
    c.line(42., 232., w - 2., 232., EDGE, 1.);
    let mut choice = None;
    for (i, aim) in AIMS.into_iter().enumerate() {
        let y = 244. + i as f32 * 49.;
        let on = b.aim == aim;
        let row = [30., y, w - 20., 45.];
        if on {
            c.fill(row, EDGE, 7.);
        } else if !b.agreed && c.over(row) {
            c.fill(row, BAR, 7.);
        }
        let name = tr!(["aim.safe", "aim.fitting", "aim.bold"][i]);
        let color = if on { LIME } else { SUB };
        c.txt(44., y + 14., name, 14., color, LEFT, true);
        c.txt(
            44.,
            y + 32.,
            g.place_text(b.places[i]),
            13.,
            INK,
            LEFT,
            false,
        );
        c.txt(
            w - 4.,
            y + 23.,
            tr!("unit.per_week", sum = money(b.budgets[i].into())),
            15.,
            if on { INK } else { SUB },
            RIGHT,
            on,
        );
        if !b.agreed && c.hit(row) {
            choice = Some(i);
        }
    }
    // Trust
    c.fill([20., 415., w, 154.], CARD, 12.);
    c.label(42., 445., tr!("board.trust"));
    let color = match b.trust {
        v if v < 27. => RED,
        v if v < 42. => ORANGE,
        _ => LIME,
    };
    let word = super::week::patience(b.trust);
    c.txt(w - 2., 445., word, 15., color, RIGHT, true);
    meter(c, [42., 464., w - 44.], b.trust, Some(27.), color);
    let text = if let Some(u) = b.ultimatum {
        tr!("board.ultimatum", points = u.need - u.won, n = u.left)
    } else {
        tr!([
            "board.trust_low",
            "board.trust_low",
            "board.trust_fair",
            "board.trust_good",
            "board.trust_good"
        ][((b.trust / 20.) as usize).min(4)])
        .into()
    };
    c.para([42., 496., w - 44., 64.], text, 14., SUB, false);
    // Money
    c.fill([20., 581., w, c.h - 601.], CARD, 12.);
    c.label(42., 611., tr!("board.money"));
    let t = g.club();
    c.txt(
        w - 2.,
        611.,
        money(t.money.into()),
        17.,
        if t.money < 0 { RED } else { LIME },
        RIGHT,
        true,
    );
    let text = match b.trouble {
        Trouble::None if b.purse() > 0 => tr!("board.purse", sum = money(b.purse().into())),
        Trouble::None => tr!("board.money_fine").into(),
        Trouble::Warned => tr!("board.money_warned").into(),
        Trouble::Banned => tr!("board.money_banned").into(),
        Trouble::Deducted => tr!("board.money_deducted").into(),
    };
    let color = if b.trouble == Trouble::None {
        SUB
    } else {
        ORANGE
    };
    c.para([42., 634., w - 44., 90.], text, 14., color, false);
    // Reputation
    c.fill([x, 141., w, 190.], CARD, 12.);
    c.label(x + 22., 171., tr!("board.fame"));
    c.txt(x + w - 22., 171., g.fame.round(), 20., BLUE, RIGHT, true);
    meter(c, [x + 22., 194., w - 44.], g.fame, None, BLUE);
    c.para(
        [x + 22., 224., w - 44., 90.],
        tr!(
            "board.fame_text",
            league = &crate::text::names().tiers[g.fame_tier()]
        ),
        14.,
        SUB,
        false,
    );
    // Stations
    c.fill([x, 343., w, c.h - 363.], CARD, 12.);
    c.txt(x + 22., 373., tr!("board.stations"), 18., INK, LEFT, true);
    let rows = ((c.h - 430.) / 40.) as usize;
    for (i, s) in g.stations.iter().rev().take(rows).enumerate() {
        let y = 414. + i as f32 * 40.;
        c.crest(x + 38., y, 14., s.club);
        c.txt(x + 64., y, c.club(s.club), 16., INK, LEFT, true);
        let years = s.until.map_or_else(
            || tr!("board.since", year = s.since),
            |end| format!("{}–{end}", s.since),
        );
        c.txt(x + w - 22., y, years, 14., SUB, RIGHT, false);
        if s.sacked {
            c.txt(
                x + w - 130.,
                y,
                tr!("board.sacked"),
                13.,
                ORANGE,
                RIGHT,
                true,
            );
        }
    }
    if let Some(i) = choice {
        let card =
            a.g.cards
                .iter()
                .position(|c| c.topic == crate::week::Topic::Target);
        if let Some(card) = card {
            a.g.decide(card, i);
        } else {
            a.g.board.aim = AIMS[i];
            a.g.board.agreed = true;
        }
        a.dirty = true;
    }
}
