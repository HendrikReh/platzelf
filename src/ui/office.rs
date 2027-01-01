use super::*;
use crate::world::{MOVERS, TIERS};
pub fn squad(c: &Canvas, a: &mut AppState) {
    let sc = &mut a.screen;
    if let Some(i) = c.group(
        [21., 83., 342., 42.],
        &all(["squad.lineup", "squad.profiles", "squad.transfers"]),
        sc.squad_tab,
    ) {
        sc.squad_tab = i;
        if i != 1 {
            sc.selected = None;
        }
    }
    if sc.squad_tab == 2 {
        market::show(c, a);
        return;
    }
    if let Some(i) = c.group(
        [c.w - 420., 84., 396., 40.],
        &a.g.live.ids.map(|i| c.club(i)),
        sc.roster,
    ) {
        sc.roster = i;
        sc.selected = None;
    }
    if sc.squad_tab == 1 {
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
        tr!("squad.number"),
        tr!("squad.player"),
        tr!("squad.position"),
        tr!("squad.deployed"),
        tr!("market.col_age"),
        tr!("squad.strength"),
        tr!("market.col_morale"),
        tr!("squad.fit"),
        tr!("squad.km"),
        tr!("squad.goals"),
        tr!("squad.yellow"),
        tr!("squad.red"),
        tr!("squad.status"),
    ];
    let cols = [
        0.034, 0.07, 0.255, 0.322, 0.385, 0.443, 0.515, 0.587, 0.645, 0.7, 0.757, 0.815, 0.92,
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
            0 => format!("{:02}", p.shirt),
            1 => p.name.clone(),
            2 => format!("{:02}", p.role as u8),
            3 => format!("{:02}", slot(i).map_or(99, |idx| ROLES[t.shape][idx] as u8)),
            _ => format!(
                "{:08}",
                match sc.sort {
                    4 => p.age.into(),
                    5 => strength(i) as u32,
                    6 => p.morale as u32,
                    7 => st.fit as u32,
                    8 => st.meters as u32,
                    9 => season(p.goals, st.goals) as u32,
                    10 => season(p.yellow, st.yellow) as u32,
                    11 => season(p.red, st.sent as u16) as u32,
                    12 => u32::from(p.ban) + p.injury.map_or(0, |i| 100 * u32::from(i.weeks)),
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
                tr!("squad.sent_off")
            } else if st.seconds > 0 {
                tr!("squad.taken_off")
            } else {
                tr!("squad.bench")
            },
            |idx| ROLES[t.shape][idx].short(),
        );

        let data = [
            p.shirt.to_string(),
            p.full_name(),
            p.role.short().into(),
            deployed.into(),
            p.age.to_string(),
            format!("{:.0}", strength(i)),
            super::week::mood(p.morale).into(),
            format!("{:.0}", st.fit),
            dec(st.meters / 1000., 1),
            season(p.goals, st.goals).to_string(),
            season(p.yellow, st.yellow).to_string(),
            season(p.red, st.sent as u16).to_string(),
            if st.hurt {
                tr!("squad.hurt").into()
            } else if let Some(injury) = p.injury {
                tr!("squad.injured", n = injury.weeks)
            } else if p.ban > 0 {
                tr!("squad.banned", n = p.ban)
            } else {
                String::new()
            },
        ];
        for (j, val) in data.iter().enumerate() {
            let color = match j {
                0 | 3 if slot(i).is_some() => KIT[s],
                10 if val != "0" => ORANGE,
                11 if val != "0" => RED,
                12 => RED,
                6 if p.morale < 40. => ORANGE,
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
                tr!("squad.changes_coach")
            } else {
                tr!("squad.changes_manual")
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
            tr!("squad.best_eleven"),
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
            tr!(
                "squad.selected",
                name = player.full_name(),
                games = player.games,
                shape = SHAPES[t.shape]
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
                    ROLES[t.shape][slot].short(),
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
                tr!("squad.swap_hint")
            } else {
                tr!("squad.view_hint")
            },
            15.,
            INK,
            LEFT,
            true,
        );
        c.txt(
            24.,
            c.h - 36.,
            if c.pro {
                tr!("squad.note_pro")
            } else {
                tr!("squad.note")
            },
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
    let home = g.league();
    let now = if sc.european || sc.cup { 2 } else { sc.scope };
    if let Some(i) = c.group(
        [21., 82., 330., 42.],
        &all(["league.germany", "league.abroad", "league.cups"]),
        now,
    ) && i != now
    {
        sc.cup = i == 2;
        sc.european = false;
        if i < 2 {
            sc.scope = i;
            sc.div = if (home > 5) == (i == 1) {
                home
            } else {
                i * TIERS
            };
            sc.round = g.round().unwrap_or(0);
        }
    }
    if sc.cup || sc.european {
        if let Some(i) = c.group(
            [363., 82., 420., 42.],
            &all(["competition.cup", "competition.europe"]),
            usize::from(sc.european),
        ) {
            sc.european = i == 1;
            sc.cup = i == 0;
        }
        if sc.european {
            super::career::europe(c, a);
        } else {
            cup(c, a);
        }
        return;
    }
    let first = sc.scope * TIERS;
    let names: Vec<_> = (first..if sc.scope == 0 { TIERS } else { 11 })
        .map(crate::world::division_name)
        .collect();
    if let Some(i) = c.group(
        [363., 82., c.w - 384., 42.],
        &names,
        sc.div.wrapping_sub(first),
    ) {
        sc.div = first + i;
        sc.round = sc.round.min(2 * g.divisions[sc.div].len() - 3);
    }
    let div = sc.div;
    let w = c.w - 469.;
    c.fill([21., 141., w, c.h - 164.], CARD, 12.);
    c.tabs(
        [39., 141., 306., 52.],
        &[tr!("league.table"), tr!("league.scorers")],
        &mut sc.tab,
    );
    let size = g.divisions[div].len();
    let ystep = ((c.h - 327.) / size as f32).min(33.);
    if sc.tab == 0 {
        let cols = [0.047, 0.142, 0.42, 0.488, 0.553, 0.618, 0.718, 0.835, 0.94];
        for (j, label) in [
            tr!("league.place"),
            tr!("league.club"),
            tr!("league.played"),
            tr!("league.won"),
            tr!("league.drawn"),
            tr!("league.lost"),
            tr!("league.goals"),
            tr!("league.difference"),
            tr!("league.points"),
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
        for (rank, id) in g.table(div).into_iter().enumerate() {
            let y = 243. + ystep * (0.5 + rank as f32);
            let t = &g.teams[id];
            if id == g.manager {
                c.fill([31., y - ystep / 2., w - 20., ystep - 1.], EDGE, 5.)
            } else if rank % 2 == 0 {
                c.fill([31., y - ystep / 2., w - 20., ystep - 1.], BAR, 5.)
            }
            let up = div < TIERS - 1 && rank < MOVERS || div >= TIERS - 1 && rank < 6;
            let down = (1..TIERS).contains(&div) && rank >= size - MOVERS;
            if up || down {
                let color = if down {
                    RED
                } else if div >= TIERS - 1 {
                    BLUE
                } else {
                    LIME
                };
                c.fill([31., y - ystep / 2., 3., ystep - 1.], color, 1.);
            }
            c.crest(21. + w * 0.113, y, (ystep * 0.4).min(10.), id);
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
            c.h - 46.,
            match div {
                0 => tr!("league.note_up"),
                5 => tr!("league.note_top"),
                6.. => tr!("league.note_europe"),
                _ => tr!("league.note_both"),
            },
            14.,
            SUB,
            LEFT,
            false,
        );
    } else {
        let mut scorers = vec![];
        for &id in &g.divisions[div] {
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
                tr!("league.scorers_empty"),
                15.,
                SUB,
                LEFT,
                false,
            );
        }
        let step = (c.h - 280.) / 12.;
        for (rank, (id, p)) in scorers.iter().take(12).enumerate() {
            let y = 226. + rank as f32 * step;
            c.txt(50., y, rank + 1, 15., SUB, LEFT, true);
            let shirt = crest::colors(*id)[0];
            c.face(
                [80., y - 17., 34., 34.],
                p.face,
                p.nation,
                p.age,
                Outfit::Player(shirt),
            );
            c.txt(126., y, p.full_name(), 16., INK, LEFT, true);
            c.txt(w * 0.55, y, c.club(*id), 15., SUB, LEFT, false);
            c.txt(
                w - 8.,
                y,
                tr!("league.goal_count", n = p.goals - p.euro_goals),
                15.,
                LIME,
                RIGHT,
                true,
            );
            c.line(45., y + step / 2., w, y + step / 2., EDGE, 1.);
        }
    }
    let x = w + 39.;
    let rounds = 2 * (size - 1);
    sc.round = sc.round.min(rounds - 1);
    c.fill([x, 141., 409., c.h - 164.], CARD, 12.);
    if c.btn([x + 17., 159., 36., 36.], "‹", false) {
        sc.round = (sc.round + rounds - 1) % rounds;
    }
    if c.btn([x + 356., 159., 36., 36.], "›", false) {
        sc.round = (sc.round + 1) % rounds;
    }
    c.txt(
        x + 204.,
        177.,
        tr!("match.day_number", n = sc.round + 1),
        17.,
        INK,
        MID,
        true,
    );
    let fixtures = g.fixtures(div, sc.round);
    let count = fixtures.len();
    for (j, pair) in fixtures.into_iter().enumerate() {
        let y = 232. + j as f32 * (420. / count as f32);
        let score = g.history[div].get(sc.round).map_or_else(
            || "–".to_string(),
            |r| format!("{} : {}", r[j].score[0], r[j].score[1]),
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
        [x + 22., c.h - 82., 365., 42.],
        tr!("league.current"),
        false,
    ) {
        sc.div = home;
        sc.scope = usize::from(home > 5);
        sc.round = g.round().unwrap_or(0);
    }
}
/// Every round of the national cup and how far the manager has come.
fn cup(c: &Canvas, a: &mut AppState) {
    use crate::cup::{DAYS, PRIZES, round_name};
    let g = &a.g;
    let cup = &g.cup;
    let w = c.w - 469.;
    c.fill([21., 141., w, c.h - 164.], CARD, 12.);
    let last = cup.pairs.len() - 1;
    let k = &mut a.screen.cup_round;
    *k = (*k).min(last);
    if c.btn([38., 158., 36., 36.], "‹", false) {
        *k = (*k + last) % (last + 1);
    }
    if c.btn([w - 32., 158., 36., 36.], "›", false) {
        *k = (*k + 1) % (last + 1);
    }
    let k = *k;
    c.txt(21. + w / 2., 176., round_name(k), 18., INK, MID, true);
    let pairs = &cup.pairs[k];
    let results = cup.results.get(k);
    let columns = pairs.len().div_ceil(16);
    let cw = (w - 20.) / columns as f32;
    let size = if columns > 1 { 13. } else { 16. };
    let step = ((c.h - 250.) / pairs.len().min(16) as f32).min(44.);
    for (i, ids) in pairs.iter().enumerate() {
        let x = 31. + (i / 16) as f32 * cw + cw / 2.;
        let y = 212. + ((i % 16) as f32 + 0.5) * step;
        if ids.contains(&g.manager) {
            c.fill(
                [x - cw / 2. + 4., y - step / 2. + 1., cw - 8., step - 2.],
                EDGE,
                5.,
            );
        }
        let line = results.map(|r| r[i]);
        let winner = line.map(|l| cup.winner_of(k, &l));
        for (s, &id) in ids.iter().enumerate() {
            c.txt(
                x + if s == 0 { -30. } else { 30. },
                y,
                c.club(id),
                size,
                if id == g.manager {
                    LIME
                } else if winner.is_none_or(|w| w == id) {
                    INK
                } else {
                    SUB
                },
                if s == 0 { RIGHT } else { LEFT },
                winner == Some(id),
            );
        }
        let pens = cup.shootouts.iter().any(|s| s.round == k && s.ids == *ids);
        let score = line.map_or("–".to_string(), |l| {
            format!(
                "{}:{}{}",
                l.score[0],
                l.score[1],
                if pens { "*" } else { "" }
            )
        });
        c.txt(x, y, score, size, BLUE, MID, true);
    }
    // The manager's own way through the cup.
    let x = w + 39.;
    c.fill([x, 141., 409., c.h - 164.], CARD, 12.);
    c.txt(x + 22., 171., tr!("cup.way"), 18., INK, LEFT, true);
    if g.cup_money() > 0 {
        c.txt(
            x + 387.,
            171.,
            tr!("cup.money", sum = crate::text::money(g.cup_money().into())),
            13.,
            LIME,
            RIGHT,
            false,
        );
    }
    for (r, &prize) in PRIZES.iter().enumerate() {
        let y = 216. + r as f32 * 62.;
        c.label(x + 22., y - 10., round_name(r));
        c.txt(
            x + 387.,
            y - 10.,
            crate::text::brief(prize.into()),
            13.,
            SUB,
            RIGHT,
            false,
        );
        let own = cup
            .pairs
            .get(r)
            .and_then(|p| p.iter().position(|ids| ids.contains(&g.manager)));
        let (text, color) = if let Some(i) = own {
            let ids = cup.pairs[r][i];
            let other = ids[usize::from(ids[0] == g.manager)];
            let place = tr!(["common.home", "common.away"][usize::from(ids[1] == g.manager)]);
            match cup.results.get(r) {
                None => (format!("{}  ·  {place}", c.club(other)), LIME),
                Some(lines) => {
                    let l = lines[i];
                    let won = cup.winner_of(r, &l) == g.manager;
                    let s = usize::from(ids[1] == g.manager);
                    let pens = cup
                        .shootouts
                        .iter()
                        .find(|p| p.round == r && p.ids == ids)
                        .map_or(String::new(), |p| {
                            tr!("cup.pens", a = p.goals[s], b = p.goals[1 - s])
                        });
                    (
                        format!(
                            "{}  ·  {}:{}{pens}",
                            c.club(other),
                            l.score[s],
                            l.score[1 - s]
                        ),
                        if won { INK } else { RED },
                    )
                }
            }
        } else if r == 0 && cup.progress(g.manager).is_some() {
            (tr!("cup.bye").to_string(), SUB)
        } else if r == last + 1 && cup.progress(g.manager).is_some_and(|p| p.1) {
            (tr!("cup.draw", n = DAYS[r - 1] + 1), SUB)
        } else {
            ("–".to_string(), SUB)
        };
        c.txt(x + 22., y + 12., text, 15., color, LEFT, true);
        c.line(x + 22., y + 32., x + 387., y + 32., EDGE, 1.);
    }
    let note = match cup.winner() {
        Some(id) => tr!("cup.winner", club = c.club(id)),
        None => tr!("cup.note").to_string(),
    };
    c.para(
        [x + 22., 658., 365., 60.],
        note,
        14.,
        if cup.winner().is_some() { LIME } else { SUB },
        false,
    );
}
pub fn club(c: &Canvas, a: &mut AppState) {
    if let Some(i) = c.group(
        [21., 82., 620., 42.],
        &all([
            "club.board",
            "club.grounds",
            "club.finances",
            "club.rivals",
            "club.history",
        ]),
        a.screen.club_tab,
    ) {
        a.screen.club_tab = i;
    }
    let g = &a.g;
    let table = g.table(g.league());
    let rank = table.iter().position(|&id| id == g.manager).unwrap_or(0) + 1;
    c.txt(
        c.w - 26.,
        103.,
        tr!("club.position", league = g.league_name(), n = rank),
        16.,
        SUB,
        RIGHT,
        true,
    );
    match a.screen.club_tab {
        0 => board::show(c, a),
        1 => grounds::show(c, a),
        2 => finances(c, a),
        3 => rivals::show(c, a),
        _ => chronicle::show(c, a),
    }
}
fn finances(c: &Canvas, a: &mut AppState) {
    let g = &a.g;
    let t = g.club();
    let w = (c.w - 52.) / 2.;
    let x = 32. + w;
    c.fill([20., 141., w, c.h - 161.], CARD, 12.);
    c.label(42., 171., tr!("club.cash"));
    let color = if t.money < 0 { ORANGE } else { LIME };
    c.txt(42., 209., money(t.money.into()), 34., color, LEFT, true);
    c.line(42., 243., w - 2., 243., EDGE, 1.);
    let col = [w - 150., w - 4.];
    c.label(42., 270., tr!("club.books"));
    c.txt(col[0], 270., season(g.year), 13., INK, RIGHT, true);
    c.txt(col[1], 270., season(g.year - 1), 13., SUB, RIGHT, true);
    let (now, old) = (g.books, g.books_closed);
    let rows: [(&str, i32, i32); 10] = [
        ("books.tickets", now.tickets, old.tickets),
        ("books.partners", now.partners, old.partners),
        ("books.prizes", now.prizes, old.prizes),
        ("books.sales", now.sales, old.sales),
        ("books.wages", -now.wages, -old.wages),
        ("books.running", -now.running, -old.running),
        ("books.signings", -now.signings, -old.signings),
        ("books.building", -now.building, -old.building),
        ("books.interest", -now.interest, -old.interest),
        ("books.extras", now.extras, old.extras),
    ];
    for (i, (key, current, last)) in rows.into_iter().enumerate() {
        let y = 302. + i as f32 * 33.;
        c.txt(42., y, tr!(key), 15., INK, LEFT, false);
        for (value, right, strong) in [(current, col[0], true), (last, col[1], false)] {
            let color = match value.signum() {
                0 => SUB,
                1 if strong => LIME,
                -1 if strong => ORANGE,
                _ => SUB,
            };
            c.txt(right, y, money(value.into()), 15., color, RIGHT, strong);
        }
    }
    c.line(42., 632., w - 2., 632., EDGE, 1.);
    c.txt(42., 660., tr!("books.result"), 17., INK, LEFT, true);
    for (value, right) in [
        (now.income() - now.spending(), col[0]),
        (old.income() - old.spending(), col[1]),
    ] {
        c.txt(
            right,
            660.,
            money(value.into()),
            17.,
            if value < 0 { ORANGE } else { LIME },
            RIGHT,
            true,
        );
    }
    c.txt(42., 706., tr!("club.autosave"), 13., SUB, LEFT, false);

    c.fill([x, 141., w, 212.], CARD, 12.);
    c.label(x + 22., 171., tr!("club.week"));
    let budget = g.board.wages();
    let spare = budget - t.weekly_wages();
    for (i, (key, value, color)) in [
        ("club.wage_budget", budget, INK),
        ("club.wages_now", t.weekly_wages(), INK),
        ("club.spare", spare, if spare < 0 { ORANGE } else { LIME }),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 204. + i as f32 * 30.;
        c.txt(x + 22., y, tr!(key), 15., INK, LEFT, false);
        c.txt(
            x + w - 22.,
            y,
            tr!("unit.per_week", sum = money(value.into())),
            16.,
            color,
            RIGHT,
            true,
        );
    }
    c.para(
        [x + 22., 290., w - 44., 56.],
        tr!("club.budget_hint"),
        13.,
        SUB,
        false,
    );

    c.fill([x, 365., w, 116.], CARD, 12.);
    c.label(x + 22., 393., tr!("club.ticket"));
    let fair = crate::world::fair_price(t.tier);
    let price = t.price;
    let mut wish = price;
    let step = (fair / 12).max(1);
    if c.btn([x + 22., 413., 44., 38.], "−", false) {
        wish = (price - step).max(2);
    }
    c.txt(x + 124., 432., money(price.into()), 20., INK, MID, true);
    if c.btn([x + 182., 413., 44., 38.], "+", false) {
        wish = (price + step).min(fair * 2);
    }
    c.para(
        [x + 246., 409., w - 262., 60.],
        tr!(
            "club.ticket_hint",
            crowd = whole(t.draw() as i64),
            fair = money(fair.into())
        ),
        13.,
        SUB,
        false,
    );

    c.fill([x, 493., w, c.h - 513.], CARD, 12.);
    let (sum, rate) = t.loan();
    let (debt, paying) = (t.debt, t.rate);
    let mut borrow = false;
    c.label(x + 22., 521., tr!("club.bank"));
    if debt == 0 {
        if c.btn(
            [x + 22., 538., w - 44., 40.],
            tr!(
                "club.loan",
                sum = money(sum.into()),
                rate = money(rate.into())
            ),
            false,
        ) {
            borrow = true;
        }
    } else {
        c.txt(
            x + 22.,
            556.,
            tr!(
                "club.loan_open",
                n = money(debt.into()),
                rate = money(paying.into())
            ),
            15.,
            ORANGE,
            LEFT,
            true,
        );
    }
    // An ordinary week: what remains decides whether the club can afford to build.
    let t = a.g.club();
    let games = crate::world::SIZES[t.tier] as f32 - 1.;
    let gate = (t.draw() * t.price as f32 * games / 34.) as i32;
    let rate = if t.debt > 0 { t.rate } else { 0 };
    let rows = [
        (tr!("books.tickets"), gate),
        (tr!("books.partners"), a.g.sponsors()),
        (tr!("books.wages"), -t.weekly_wages()),
        (tr!("books.running"), -t.weekly_running() - rate),
    ];
    let y = 612.;
    c.label(x + 22., y, tr!("club.ordinary_week"));
    let total: i32 = rows.iter().map(|r| r.1).sum();
    for (i, (label, sum)) in rows
        .into_iter()
        .chain([(tr!("club.left_over"), total)])
        .enumerate()
    {
        let (y, last) = (y + 26. + i as f32 * 23., i == 4);
        let color = match sum {
            0.. if last => LIME,
            0.. => INK,
            _ => ORANGE,
        };
        c.txt(
            x + 22.,
            y,
            label,
            14.,
            if last { INK } else { SUB },
            LEFT,
            last,
        );
        c.txt(x + w - 22., y, money(sum.into()), 14., color, RIGHT, true);
    }
    let manager = a.g.manager;
    if borrow {
        a.g.borrow();
        a.dirty = true;
    }
    if wish != price {
        a.g.teams[manager].price = wish;
        a.dirty = true;
    }
}
