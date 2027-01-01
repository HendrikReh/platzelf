//! Transfers: candidates, one negotiation at a time, and the own contracts.
use super::*;
use crate::{
    club::round_sum,
    market::{Answer, LARGEST, SMALLEST, Terms},
};

fn role_name(role: u8) -> &'static str {
    tr!([
        "market.role_squad",
        "market.role_minutes",
        "market.role_first"
    ][usize::from(role.min(2))])
}
pub fn show(c: &Canvas, a: &mut AppState) {
    if let Some(i) = c.group(
        [c.w - 420., 84., 396., 40.],
        &all(["market.candidates", "market.contracts"]),
        a.screen.market_tab,
    ) {
        a.screen.market_tab = i;
        a.screen.release = None;
    }
    let open = a.g.window();
    c.dot(382., 104., 5., if open { LIME } else { ORANGE });
    c.txt(
        395.,
        104.,
        if open {
            tr!("market.open")
        } else {
            tr!("market.closed")
        },
        14.,
        if open { LIME } else { ORANGE },
        LEFT,
        true,
    );
    if a.screen.market_tab == 1 {
        contracts(c, a);
        return;
    }
    let w = 560.;
    c.fill([20., 141., w, c.h - 161.], CARD, 12.);
    if a.g.candidates.is_empty() {
        c.para(
            [42., 170., w - 44., 200.],
            tr!("market.empty"),
            15.,
            SUB,
            false,
        );
    }
    let current = a
        .screen
        .candidate
        .and_then(|id| a.g.candidates.iter().position(|c| c.player.id == id))
        .unwrap_or(0);
    let step = ((c.h - 181.) / a.g.candidates.len().max(1) as f32).min(48.);
    for (i, cand) in a.g.candidates.iter().enumerate() {
        let y = 151. + step * i as f32;
        let b = [28., y, w - 16., step - 3.];
        let hot = c.over(b);
        if hot && c.click {
            a.screen.candidate = Some(cand.player.id);
            a.screen.answer = None;
        }
        if i == current || hot {
            c.fill(b, if i == current { EDGE } else { BAR }, 7.);
        }
        let p = &cand.player;
        let shirt = cand.from.map_or(SUB, |id| crest::colors(id)[0]);
        let mid = y + (step - 3.) / 2.;
        c.face(
            [34., y + 1., step - 5., step - 5.],
            p.face,
            p.nation,
            p.age,
            Outfit::Player(shirt),
        );
        let gone = if cand.closed { SUB } else { INK };
        c.txt(84., mid - 8., p.full_name(), 15., gone, LEFT, true);
        c.txt(
            84.,
            mid + 9.,
            cand.from.map_or(tr!("market.free"), |id| c.club(id)),
            12.,
            SUB,
            LEFT,
            false,
        );
        c.txt(290., mid, p.role.short(), 13., BLUE, LEFT, true);
        c.txt(
            336.,
            mid,
            tr!("market.age", n = p.age),
            13.,
            SUB,
            LEFT,
            false,
        );
        c.txt(406., mid, p.overall().round(), 16., LIME, MID, true);
        c.txt(
            w - 4.,
            mid,
            if cand.closed {
                tr!("market.off")
            } else {
                cand.reason.text()
            },
            12.,
            SUB,
            RIGHT,
            false,
        );
    }
    if !a.g.candidates.is_empty() {
        desk(c, a, current, [596., 141., c.w - 616., c.h - 161.]);
    } else if let Some((text, color)) = &a.screen.answer {
        c.fill([596., 141., c.w - 616., 120.], CARD, 12.);
        c.para([618., 166., c.w - 660., 90.], text, 16., *color, true);
    }
}
fn desk(c: &Canvas, a: &mut AppState, i: usize, [x, y, w, h]: Box2) {
    let cand = &a.g.candidates[i];
    let p = &cand.player;
    let id = p.id;
    if a.screen.candidate != Some(id) {
        a.screen.candidate = Some(id);
        a.screen.offer = Default::default();
    }
    if a.screen.offer == Terms::default() || a.screen.offer.years == 0 {
        a.screen.offer = super::week::opening(cand.wants);
    }
    c.fill([x, y, w, h], CARD, 12.);
    let shirt = cand.from.map_or(SUB, |id| crest::colors(id)[0]);
    c.fill([x + 20., y + 20., 132., 132.], BAR, 10.);
    c.face(
        [x + 20., y + 20., 132., 132.],
        p.face,
        p.nation,
        p.age,
        Outfit::Player(shirt),
    );
    let tx = x + 172.;
    c.txt(tx, y + 34., p.full_name(), 22., INK, LEFT, true);
    c.txt(
        tx,
        y + 61.,
        tr!(
            "market.line",
            role = p.role.short(),
            age = p.age,
            country = tr!(crate::europe::COUNTRIES[p.nation]),
            club = cand.from.map_or(tr!("market.free"), |id| c.club(id))
        ),
        13.,
        SUB,
        LEFT,
        false,
    );
    c.txt(
        tx,
        y + 90.,
        tr!(
            "market.strength",
            now = p.overall().round(),
            outlook = p.outlook()
        ),
        15.,
        LIME,
        LEFT,
        true,
    );
    c.para(
        [tx, y + 106., w - 190., 50.],
        p.traits
            .iter()
            .map(|t| tr!("market.trait", name = t.name(), effect = t.effect()))
            .collect::<Vec<_>>()
            .join("  "),
        13.,
        SUB,
        false,
    );
    c.line(x + 20., y + 170., x + w - 20., y + 170., EDGE, 1.);
    c.para(
        [x + 20., y + 182., w - 40., 44.],
        tr!(
            "market.wish",
            name = &p.name,
            reason = cand.reason.text(),
            wage = money(around(cand.wants.wage).into()),
            role = role_name(cand.wants.role)
        ),
        14.,
        INK,
        false,
    );
    if let Some(other) = cand.bidder {
        c.txt(
            x + 20.,
            y + 234.,
            tr!("market.bidder", club = c.club(other)),
            13.,
            ORANGE,
            LEFT,
            true,
        );
    }
    let own = {
        let t = a.g.club();
        let mut same: Vec<_> = t.players.iter().filter(|q| q.role == p.role).collect();
        same.sort_by(|a, b| b.overall().total_cmp(&a.overall()));
        same.iter()
            .take(3)
            .map(|q| format!("{} {:.0}", q.name, q.overall()))
            .collect::<Vec<_>>()
            .join("  ·  ")
    };
    c.txt(
        x + 20.,
        y + 254.,
        tr!("market.compare", role = p.role.short(), list = own),
        13.,
        SUB,
        LEFT,
        false,
    );
    let wants = cand.wants;
    let counter = cand.counter;
    let closed = cand.closed;
    let offer = &mut a.screen.offer;
    let mut row = y + 290.;
    let lx = x + 20.;
    let cx = x + w - 20. - 232.;
    let mut stepper = |label: String, value: String, down: &mut dyn FnMut(i32)| {
        c.txt(lx, row, label, 15., INK, LEFT, true);
        if c.btn([cx, row - 17., 42., 34.], "−", false) {
            down(-1);
        }
        c.txt(cx + 116., row, value, 16., LIME, MID, true);
        if c.btn([cx + 190., row - 17., 42., 34.], "+", false) {
            down(1);
        }
        row += 42.;
    };
    let nudge = |value: i32, base: i32, d: i32| {
        let step = round_sum((base as f32 * 0.05).max(1.)).max(1);
        (value + d * step).max(1)
    };
    if wants.fee > 0 {
        let (fee, base) = (offer.fee, wants.fee);
        stepper(tr!("market.fee").into(), money(fee.into()), &mut |d| {
            offer.fee = nudge(fee, base, d)
        });
    }
    let (wage, base) = (offer.wage, wants.wage);
    stepper(
        tr!("market.wage").into(),
        tr!("unit.per_week", sum = money(wage.into())),
        &mut |d| offer.wage = nudge(wage, base, d),
    );
    let years = offer.years;
    stepper(
        tr!("market.years").into(),
        (a.g.year + years).to_string(),
        &mut |d| offer.years = (years as i32 + d).clamp(1, 4) as usize,
    );
    c.txt(lx, row, tr!("market.role"), 15., INK, LEFT, true);
    if let Some(v) = c.group(
        [x + 168., row - 18., w - 188., 36.],
        &all([
            "market.role_squad",
            "market.role_minutes",
            "market.role_first",
        ]),
        usize::from(offer.role),
    ) {
        offer.role = v as u8;
    }
    row += 44.;
    let offer = *offer;
    let t = a.g.club();
    let limit = a.g.board.wages();
    let after = limit - t.weekly_wages() - offer.wage;
    let purse = a.g.board.purse();
    let strained = after < -limit / 5 || offer.fee > purse.min(t.money).max(0);
    c.txt(
        lx,
        row,
        tr!(
            "market.after",
            sum = money(after.into()),
            cash = money((purse - offer.fee).into())
        ),
        13.,
        if after < 0 || strained { ORANGE } else { SUB },
        LEFT,
        false,
    );
    let by = y + h - 60.;
    let note = if !a.g.window() {
        Some(tr!("market.wait").to_string())
    } else if t.players.len() >= LARGEST {
        Some(tr!("market.full", n = LARGEST))
    } else if a.g.forbids(0) {
        Some(tr!("market.own_rule").to_string())
    } else if a.g.forbids(offer.fee) {
        Some(tr!("market.own_rule_fee").to_string())
    } else if a.g.ban_on_transfers {
        Some(tr!("market.ban").to_string())
    } else if closed {
        Some(tr!("market.refused").to_string())
    } else if strained {
        Some(tr!("market.strained").to_string())
    } else {
        None
    };
    if let Some(note) = note {
        c.para([lx, by - 2., w - 40., 50.], note, 15., ORANGE, true);
        return;
    }
    if let Some(back) = counter {
        c.para(
            [lx, by - 62., w - 40., 50.],
            tr!(
                "market.counter",
                wage = money(back.wage.into()),
                fee = money(back.fee.into()),
                role = role_name(back.role),
                until = a.g.year + back.years
            ),
            14.,
            BLUE,
            true,
        );
    } else if let Some((text, color)) = &a.screen.answer {
        c.para([lx, by - 46., w - 40., 40.], text, 14., *color, true);
    }
    let half = (w - 52.) / 2.;
    let mut send = None;
    if c.btn([lx, by, half, 42.], tr!("market.offer"), counter.is_none()) {
        send = Some(offer);
    }
    if let Some(back) = counter
        && c.btn([lx + half + 12., by, half, 42.], tr!("market.accept"), true)
    {
        send = Some(back);
    }
    if let Some(terms) = send {
        let name = p.full_name();
        let answer = a.g.offer(i, terms);
        a.dirty = true;
        a.screen.selected = None;
        a.screen.answer = Some(match answer {
            Answer::Yes => {
                a.screen.candidate = None;
                (tr!("market.signed", name = name), LIME)
            }
            Answer::Counter => (String::new(), BLUE),
            Answer::No => (tr!("market.refused").into(), ORANGE),
            Answer::Lost => (tr!("market.lost", name = name), ORANGE),
            Answer::Impossible => (tr!("market.impossible").into(), ORANGE),
        });
    }
}
/// Agents talk in round figures.
fn around(value: i32) -> i32 {
    let step = round_sum((value as f32 * 0.12).max(1.)).max(1);
    (value + step / 2) / step * step
}
fn contracts(c: &Canvas, a: &mut AppState) {
    let g = &a.g;
    let t = g.club();
    let w = c.w - 40.;
    c.fill([20., 141., w, c.h - 161.], CARD, 12.);
    let cols = [38., 226., 278., 328., 384., 470., 562., 660., 860.];
    for (x, label) in cols.iter().zip([
        tr!("squad.player"),
        tr!("squad.position"),
        tr!("market.col_age"),
        tr!("squad.strength"),
        tr!("market.col_wage"),
        tr!("market.col_until"),
        tr!("market.col_morale"),
        tr!("market.col_outlook"),
        tr!("market.col_promise"),
    ]) {
        c.label(*x, 163., label);
    }
    let mut order: Vec<usize> = (0..t.players.len()).collect();
    order.sort_by(|&x, &y| {
        let (p, q) = (&t.players[x], &t.players[y]);
        (p.role as u8)
            .cmp(&(q.role as u8))
            .then(q.overall().total_cmp(&p.overall()))
    });
    let step = ((c.h - 262.) / order.len() as f32).min(24.);
    let can = g.live.time == 0 && t.players.len() > SMALLEST;
    let mut release = None;
    for (row, &i) in order.iter().enumerate() {
        let p = &t.players[i];
        let y = 178. + step * (row as f32 + 0.5);
        if row % 2 == 0 {
            c.fill([28., y - step / 2., w - 16., step - 1.], BAR, 4.);
        }
        let ending = p.until <= g.year + 1;
        for (x, value, color) in [
            (cols[0], p.full_name(), INK),
            (cols[1], p.role.short().to_string(), SUB),
            (cols[2], p.age.to_string(), INK),
            (cols[3], format!("{:.0}", p.overall()), LIME),
            (cols[4], money(p.wage.into()), INK),
            (
                cols[5],
                if p.leaving {
                    tr!("market.leaves").to_string()
                } else {
                    p.until.to_string()
                },
                if ending { ORANGE } else { INK },
            ),
            (
                cols[6],
                super::week::mood(p.morale).to_string(),
                if p.morale < 40. { ORANGE } else { INK },
            ),
            (cols[7], p.outlook(), SUB),
            (cols[8], role_name(p.promise).to_string(), SUB),
        ] {
            c.txt(x, y, value, 13., color, LEFT, x == cols[0]);
        }
        if can {
            let b = [c.w - 128., y - step / 2. + 1., 96., step - 3.];
            let sure = a.screen.release == Some(p.id);
            if c.over(b) || sure {
                c.fill(b, if sure { RED } else { EDGE }, 4.);
            }
            c.txt(
                c.w - 80.,
                y,
                if sure {
                    tr!("market.sure")
                } else {
                    tr!("market.release")
                },
                12.,
                if sure { BG } else { SUB },
                MID,
                true,
            );
            if c.hit(b) {
                release = Some((p.id, sure));
            }
        }
    }
    if let Some((id, sure)) = release {
        if sure {
            a.g.release(id);
            a.screen.release = None;
            a.screen.selected = None;
            a.dirty = true;
        } else {
            a.screen.release = Some(id);
        }
    }
    let t = a.g.club();
    let y = c.h - 58.;
    let more = ((a.g.spoilt() - 1.) * 100.).round();
    if more >= 1. {
        c.txt(
            38.,
            c.h - 36.,
            tr!("market.spoilt", n = more),
            13.,
            SUB,
            LEFT,
            false,
        );
    }
    c.txt(
        38.,
        y,
        tr!(
            "market.wages",
            sum = money(t.weekly_wages().into()),
            budget = money(a.g.board.wages().into())
        ),
        15.,
        if t.weekly_wages() > a.g.board.wages() {
            ORANGE
        } else {
            INK
        },
        LEFT,
        true,
    );
    c.txt(
        c.w - 40.,
        y,
        if t.pro {
            tr!("market.release_pro")
        } else {
            tr!("market.release_amateur")
        },
        13.,
        SUB,
        RIGHT,
        false,
    );
}
