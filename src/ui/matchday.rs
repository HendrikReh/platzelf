use super::*;
pub fn show(c: &Canvas, a: &mut AppState, texture: TextureId, space: bool) {
    let (w, h) = (c.w, c.h);
    let sx = w - 343.;
    let pw = sx - 38.;
    let m = &a.g.live;
    let cx = 20. + pw / 2.;
    c.fill([20., 78., pw, 94.], CARD, 12.);
    c.txt(cx, 97., a.g.competition(), 13., SUB, MID, true);
    c.txt(
        cx,
        130.,
        format!("{}  :  {}", m.score[0], m.score[1]),
        34.,
        INK,
        MID,
        true,
    );
    let status = match m.time {
        0 => tr!("match.before"),
        2700 if !a.running => tr!("match.half_time"),
        5400 => tr!("match.full_time"),
        _ if !a.running => tr!("match.paused"),
        1..=2700 => tr!("match.first_half"),
        _ => tr!("match.second_half"),
    };
    c.txt(cx, 158., status, 12., LIME, MID, true);
    for (s, kit) in KIT.into_iter().enumerate() {
        let d = if s == 0 { -1. } else { 1. };
        let align = if s == 0 { RIGHT } else { LEFT };
        let x = cx + d * pw * 0.154;
        c.crest(x + d * 183., 125., 26., m.ids[s]);
        c.txt(
            x,
            118.,
            c.club(m.ids[s]),
            if c.club(m.ids[s]).len() > 13 {
                18.
            } else {
                21.
            },
            INK,
            align,
            true,
        );
        c.txt(
            x,
            143.,
            format!(
                "{}    ·    {}",
                tr!(["common.home", "common.away"][s]),
                SHAPES[m.tactics[s].shape]
            ),
            13.,
            kit,
            align,
            true,
        );
    }
    let fw = pw.min((h - 272.) * 122. / 80.);
    let fh = fw * 80. / 122.;
    let fy = 182. + (h - 272. - fh) / 2.;
    let fx = cx - fw / 2.;
    c.p.add(
        egui::epaint::RectShape::filled(c.rect([fx, fy, fw, fh]), (10. * c.k) as u8, C::WHITE)
            .with_texture(texture, Rect::from_min_max(pos2(0., 0.), pos2(1., 1.))),
    );
    let point = |[x, y]: Point| (fx + (8.5 + x) * fw / 122., fy + (6. + y) * fh / 80.);
    if a.screen.heat {
        heatmap::paint(c, a, point);
    }
    let interp = |u: Point, v: Point| {
        if a.running && m.time > 0 {
            [
                u[0] + (v[0] - u[0]) * a.fraction,
                u[1] + (v[1] - u[1]) * a.fraction,
            ]
        } else {
            v
        }
    };
    // A paused tactics board shows the proposed shape without moving the simulation.
    let board = !a.running && a.screen.panel == 0 && !a.screen.heat;
    let location = |s: usize, i: usize| {
        if board {
            base(m.tactics[s].shape, i, s)
        } else {
            interp(a.old[s][i], m.pos[s][i])
        }
    };
    let mut swap = None;
    let mut edit_run = None;
    let mut on_player = false;
    let team = &a.g.teams[a.g.manager];
    if !a.running && a.screen.panel == 0 && m.time < 5400 {
        for (slot, run) in team.runs.iter().enumerate() {
            if let Some(target) = run {
                let (x, y) = point(location(a.g.side(), slot));
                let (u, v) = point(mirror(*target, a.g.side()));
                c.line(x, y, u, v, ORANGE, 2.);
                c.dot(u, v, 6., ORANGE);
                c.dot(u, v, 3., BG);
            }
        }
        if let Some((s, p)) = a.screen.selected
            && s == a.g.side()
            && let Some(i) = m.line[s].iter().position(|&id| id == p)
            && i > 0
        {
            let target = [
                (c.mouse.x / c.k - fx) / fw * 122. - 8.5,
                (c.mouse.y / c.k - fy) / fh * 80. - 6.,
            ];
            if (0.0..105.).contains(&target[0]) && (0.0..68.).contains(&target[1]) {
                c.ctx.set_cursor_icon(CursorIcon::Crosshair);
                if c.click {
                    edit_run = Some((i, mirror(target, s)));
                }
            }
        }
    }
    for (s, kit) in KIT.into_iter().enumerate() {
        let t = &a.g.teams[m.ids[s]];
        for i in 0..11 {
            let p = m.line[s][i];
            if p == 99 {
                continue;
            }
            let (x, y) = point(location(s, i));
            let target = [x - 18., y - 17., 36., 42.];
            let hot = c.over(target);
            on_player |= hot;
            if hot && c.down && s == a.g.side() {
                a.screen.drag = Some(p);
            }
            if hot
                && c.release
                && s == a.g.side()
                && let Some(from) = a.screen.drag
                && from != p
            {
                swap = Some((i, from))
            }
            if hot && c.click {
                if let Some((team, id)) = a.screen.selected
                    && team == s
                    && s == a.g.side()
                    && id != p
                    && a.screen.panel == 0
                {
                    swap = Some((i, id))
                } else {
                    a.screen.selected = Some((s, p));
                    a.screen.panel = 0;
                }
            }
            if hot || a.screen.selected == Some((s, p)) {
                c.dot(x, y, 16., INK);
            }
            c.dot(x + 1., y + 2., 13.7, C::from_black_alpha(120));
            c.dot(x, y, 13.4, BG);
            c.dot(
                x,
                y,
                11.8,
                if i == 0 {
                    if s == 0 {
                        ORANGE
                    } else {
                        C::from_rgb(255, 154, 192)
                    }
                } else {
                    kit
                },
            );
            c.txt(x, y + 0.3, t.players[p].shirt, 13., BG, MID, true);
            if m.stats[s][p].yellow > 0 {
                c.fill([x + 9., y - 14., 6., 9.], C::YELLOW, 1.);
            }
            if (!a.running && !a.screen.heat) || hot {
                let name = &t.players[p].name;
                let width = 10. + 7. * name.chars().count() as f32;
                c.fill(
                    [x - width / 2., y + 15., width, 16.],
                    C::from_black_alpha(158),
                    4.,
                );
                c.txt(x, y + 23., name, 11.5, INK, MID, true);
            }
        }
    }
    let (mut bx, mut by) = point(if board {
        [52.5, 34.]
    } else {
        interp(a.old_ball, m.ball)
    });
    if m.time > 0 && !board {
        bx += if m.owner == 0 { 15. } else { -15. };
        by -= 6.;
    }
    c.dot(bx, by + 1., 6.8, BG);
    c.dot(bx, by, 5.6, INK);
    c.dot(bx, by, 2.4, BG);
    for j in 0..5 {
        let angle = j as f32 * 1.257;
        c.dot(bx + 4.9 * angle.sin(), by + 4.9 * angle.cos(), 1.1, BG);
    }
    if a.running
        && let Some(e) = m.log.iter().rev().find(|e| e.note.headline())
        && m.time - e.second < (3u32 << a.g.speed).clamp(6, 100)
    {
        c.fill([cx - 157., fy + 9., 314., 31.], BG, 8.);
        c.txt(
            cx,
            fy + 24.,
            format!(
                "{}   {}    {}",
                tr!("unit.minutes", n = e.second.div_ceil(60)),
                e.label(),
                e.detail(&a.g.teams[m.ids[e.side]])
            ),
            14.,
            KIT[e.side],
            MID,
            true,
        );
    }
    if !on_player && let Some((slot, target)) = edit_run {
        let team = &mut a.g.teams[a.g.manager];
        if team.runs[slot].is_some() || team.runs.iter().flatten().count() < 3 {
            team.runs[slot] = Some(target);
            team.practice = 0;
            for p in &mut team.players {
                p.dev.familiarity = 0.;
            }
            a.dirty = true;
            a.screen.selected = None;
        }
    }
    if let Some((i, p)) = swap {
        if a.g.live.swap(a.g.side(), i, p, &a.g.teams) {
            a.dirty = true
        }
        a.screen.selected = None;
    }
    c.fill([sx, 78., 323., h - 98.], CARD, 12.);
    let old_panel = a.screen.panel;
    c.tabs(
        [sx + 8., 78., 307., 50.],
        &[
            tr!("match.tactics"),
            tr!("match.stats"),
            tr!("match.ticker"),
            tr!("match.heatmap"),
        ],
        &mut a.screen.panel,
    );
    if a.screen.panel == 3 && old_panel != 3 {
        a.screen.heat = true;
        a.screen.selected = None;
    }
    match a.screen.panel {
        0 => tactics(c, a, sx + 17.),
        1 => numbers(c, a, sx + 17.),
        2 => ticker(c, a, sx + 17.),
        _ => heatmap::controls(c, a, sx + 17.),
    }
    if let Some(p) = a.screen.drag
        && c.ctx.input(|i| i.pointer.is_decidedly_dragging())
    {
        let (x, y) = (c.mouse.x / c.k, c.mouse.y / c.k);
        c.dot(x, y, 15., KIT[a.g.side()]);
        c.txt(x, y, a.g.club().players[p].shirt, 15., BG, MID, true);
    }
    playback(c, a, pw, space);
}
/// Decisions still open at kick-off go to the assistant.
fn kick_off(a: &mut AppState) {
    if a.g.live.time == 0 {
        a.g.delegate_cards();
        a.old = a.g.live.pos;
        a.old_ball = a.g.live.ball;
    }
}
fn playback(c: &Canvas, a: &mut AppState, w: f32, space: bool) {
    let y = c.h - 76.;
    c.fill([20., y, w, 56.], CARD, 12.);
    let time = a.g.live.time;
    c.txt(
        43.,
        y + 28.,
        format!("{:02}:{:02}", time / 60, time % 60),
        20.,
        INK,
        LEFT,
        true,
    );
    if time == 5400 {
        c.txt(
            140.,
            y + 28.,
            if let Some(k) = a.g.cup_round().filter(|_| a.g.midweek) {
                cup_result(&a.g, k)
            } else if let e = &a.g.europe
                && a.g.midweek
                && let Some(k) = a.g.midweek_round()
                && k >= 9
                && (k % 2 == 1 || k == 16)
            {
                let win = e.winners.contains(&a.g.manager);
                format!(
                    "{}{}",
                    if win {
                        if k == 16 {
                            tr!("match.title_won")
                        } else {
                            tr!("match.advanced")
                        }
                    } else {
                        tr!("match.knocked_out")
                    },
                    if e.shootouts
                        .iter()
                        .any(|(i, id)| *i == k && a.g.live.ids.contains(id))
                    {
                        tr!("match.on_penalties")
                    } else {
                        ""
                    }
                )
            } else {
                tr!("match.full_time_crowd", n = whole(a.g.live.crowd as i64))
            },
            15.,
            SUB,
            LEFT,
            true,
        );
        if c.btn(
            [w - 166., y + 9., 172., 38.],
            if a.g.last_day() {
                tr!("menu.review")
            } else {
                if a.g.gap(a.g.manager) == 3 {
                    tr!("match.next_europe")
                } else {
                    tr!("match.next")
                }
            },
            true,
        ) {
            if a.g.last_day() {
                a.menu(Page::Season);
                return;
            }
            a.g.next();
            a.screen = Screen::new(&a.g);
            a.screen.fonts = true;
            a.dirty = true;
        }
        return;
    }
    let play = [122., y + 9., 139., 38.];
    if c.btn(
        play,
        if a.running {
            tr!("match.pause")
        } else if time == 0 {
            tr!("match.kick_off")
        } else {
            tr!("match.continue")
        },
        true,
    ) || space
    {
        kick_off(a);
        a.running = !a.running;
        a.screen.selected = None;
    }
    if a.running {
        for j in [0., 6.] {
            c.fill([145. + j, y + 22., 3., 12.], BG, 0.)
        }
    } else {
        c.poly(&[(145., y + 21.), (156., y + 28.), (145., y + 35.)], BG);
    }
    if let Some(i) = c.group(
        [277., y + 9., w - 432., 38.],
        &["1×", "2×", "4×", "8×", "16×", "32×", "64×", "128×"],
        a.g.speed,
    ) {
        a.g.speed = i;
        a.dirty = true;
    }
    if c.btn(
        [w - 140., y + 9., 145., 38.],
        if time < 2700 {
            tr!("match.to_half")
        } else {
            tr!("match.to_full")
        },
        false,
    ) {
        a.running = false;
        kick_off(a);
        a.g.live.until(
            if time < 2700 { 2700 } else { 5400 },
            &a.g.teams,
            Some(a.g.manager),
        );
        a.g.settle();
        a.fraction = 0.;
        a.screen.panel = 1;
        a.dirty = true;
    }
}
/// Who goes through, and after how many penalties.
fn cup_result(g: &Game, round: usize) -> String {
    let cup = &g.cup;
    let line = cup
        .results
        .get(round)
        .and_then(|r| r.iter().find(|l| l.ids.contains(&g.manager)));
    let Some(line) = line else {
        return String::new();
    };
    let won = cup.winner_of(round, line) == g.manager;
    let text = match (won, round) {
        (true, 6) => tr!("match.cup_won"),
        (true, _) => tr!("match.advanced"),
        _ => tr!("match.knocked_out"),
    };
    let s = g.side();
    let pens = cup
        .shootouts
        .iter()
        .find(|p| p.round == round && p.ids == line.ids)
        .map_or(String::new(), |p| {
            tr!("cup.pens", a = p.goals[s], b = p.goals[1 - s])
        });
    format!("{text}{pens}")
}
fn tactics(c: &Canvas, a: &mut AppState, x: f32) {
    let s = a.g.side();
    let scouted = a.g.scouted();
    let usual = a.g.live.time < 300;
    let t = &mut a.g.teams[a.g.manager];
    let m = &mut a.g.live;
    let over = m.time == 5400;
    let mut changed = false;
    for (j, (title, items, value)) in [
        (tr!("tactics.shape"), SHAPES, &mut t.shape),
        (
            tr!("tactics.plan"),
            all(["tactics.defensive", "tactics.balanced", "tactics.attacking"]),
            &mut t.plan,
        ),
        (
            tr!("tactics.press"),
            [
                tr!("tactics.low"),
                tr!("tactics.medium"),
                tr!("tactics.high"),
            ],
            &mut t.press,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 152. + j as f32 * 70.;
        c.label(x, y, title);
        // Every choice has a counter. Show who has the better of it.
        if let Some(other) = scouted {
            let (word, color) = match m.tactics[s].edges(other)[j] {
                1 => (tr!("tactics.ahead"), LIME),
                -1 => (tr!("tactics.behind"), ORANGE),
                _ => (tr!("tactics.even"), SUB),
            };
            c.txt(x + 289., y, word, 12., color, RIGHT, true);
        }
        if let Some(i) = c.group([x, y + 14., 289., 36.], &items, *value)
            && !over
        {
            *value = i;
            if m.time == 0 && j == 0 {
                m.pos[s] = std::array::from_fn(|slot| base(i, slot, s))
            }
            changed = true;
        }
    }
    if changed {
        m.sync(&a.g.teams);
        a.dirty = true;
    }
    let t = &a.g.teams[a.g.manager];
    let plan = match scouted {
        Some(p) if usual => tr!("tactics.usually", plan = p.text()),
        Some(p) => tr!("tactics.opponent", plan = p.text()),
        None => tr!("tactics.unknown").into(),
    };
    c.txt(x, 360., plan, 12., KIT[1 - s], LEFT, true);
    let read = m.read[s];
    c.txt(
        x,
        379.,
        tr!([
            "tactics.read_little",
            "tactics.read_some",
            "tactics.read_well"
        ][usize::from(read > 0.2) + usize::from(read > 0.5)]),
        12.,
        if read > 0.5 { ORANGE } else { SUB },
        LEFT,
        false,
    );
    c.line(x, 394., x + 289., 394., EDGE, 1.);
    c.label(x, 416., tr!("tactics.bench"));
    c.txt(
        x + 289.,
        416.,
        tr!("tactics.changes", n = m.subs[s]),
        12.,
        SUB,
        RIGHT,
        false,
    );
    let mut y = 448.;
    let mut reserves: Vec<_> = (0..t.players.len())
        .filter(|p| !m.line[s].contains(p))
        .collect();
    reserves.sort_by_key(|&p| m.stats[s][p].sent);
    let pages = reserves.len().div_ceil(6);
    if pages > 1
        && c.btn(
            [x + 100., 402., 82., 27.],
            format!("{} / {}  ›", a.screen.reserve_page + 1, pages),
            false,
        )
    {
        a.screen.reserve_page = (a.screen.reserve_page + 1) % pages;
    }
    for p in reserves.into_iter().skip(a.screen.reserve_page * 6).take(6) {
        let player = &t.players[p];
        let st = &m.stats[s][p];
        let b = [x, y - 14., 289., 28.];
        let disabled = st.seconds > 0 || !player.available() || st.sent;
        let hot = c.over(b);
        if hot || a.screen.selected == Some((s, p)) {
            c.fill(b, BAR, 5.)
        }
        if hot && c.down && !disabled {
            a.screen.drag = Some(p)
        }
        if hot && c.click {
            a.screen.selected = Some((s, p));
        }
        c.txt(
            x + 15.,
            y,
            player.shirt,
            13.,
            if disabled { SUB } else { KIT[s] },
            MID,
            true,
        );
        c.txt(x + 38., y, player.role.short(), 12., SUB, LEFT, true);
        c.txt(
            x + 77.,
            y,
            format!("{}. {}", &player.first[..1], player.name),
            14.,
            if disabled { SUB } else { INK },
            LEFT,
            false,
        );
        if disabled {
            c.txt(
                x + 286.,
                y,
                if st.sent {
                    tr!("event.red")
                } else if st.seconds > 0 {
                    tr!("common.off")
                } else {
                    if player.injury.is_some() {
                        tr!("tactics.injured")
                    } else {
                        tr!("tactics.banned")
                    }
                },
                12.,
                RED,
                RIGHT,
                true,
            );
        } else {
            c.fill([x + 201., y - 2., 40., 4.], EDGE, 2.);
            c.fill([x + 201., y - 2., st.fit * 0.4, 4.], LIME, 2.);
            c.txt(x + 286., y, percent(st.fit.round()), 12., SUB, RIGHT, false);
        }
        y += 29.;
    }
    let y = c.h - 109.;
    c.fill([x, y, 289., 74.], BG, 8.);
    if let Some((s, p)) = a.screen.selected {
        let t = &a.g.teams[m.ids[s]];
        let pl = &t.players[p];
        let st = &m.stats[s][p];
        let i = m.line[s].iter().position(|&n| n == p);
        c.txt(
            x + 12.,
            y + 15.,
            format!(
                "{}  {} {}   ·   {}",
                pl.shirt,
                pl.first,
                pl.name,
                pl.role.short()
            ),
            14.,
            KIT[s],
            LEFT,
            true,
        );
        c.txt(
            x + 12.,
            y + 36.,
            tr!(
                "tactics.player_line",
                rating = i
                    .map_or(pl.overall(), |slot| pl.rating_at(t.shape, slot, st.fit))
                    .round(),
                fit = percent(st.fit.round()),
                km = tr!("unit.km", n = dec(st.meters / 1000., 1))
            ),
            13.,
            INK,
            LEFT,
            false,
        );
        if s == a.g.side()
            && !over
            && !a.running
            && let Some(k) = i
            && k > 0
        {
            if t.runs[k].is_some() {
                if c.hit([x + 8., y + 45., 265., 27.]) {
                    a.g.teams[a.g.manager].runs[k] = None;
                    a.dirty = true;
                    a.screen.selected = None;
                }
                c.txt(
                    x + 12.,
                    y + 56.,
                    tr!("tactics.run_clear"),
                    13.,
                    ORANGE,
                    LEFT,
                    true,
                );
            } else {
                c.txt(
                    x + 12.,
                    y + 56.,
                    if t.runs.iter().flatten().count() < 3 {
                        tr!("tactics.run_add")
                    } else {
                        tr!("tactics.run_full")
                    },
                    13.,
                    ORANGE,
                    LEFT,
                    false,
                );
            }
        } else {
            c.txt(
                x + 12.,
                y + 56.,
                if s == a.g.side() && !over {
                    tr!("tactics.swap")
                } else {
                    tr!("tactics.details")
                },
                12.,
                SUB,
                LEFT,
                false,
            );
        }
        if c.hit([x + 5., y, 240., 30.]) {
            a.screen.page = tab::SQUAD;
            a.screen.squad_tab = 1;
            a.screen.roster = s;
            a.running = false;
        }
        c.txt(
            x + 224.,
            y + 15.,
            tr!("tactics.profile"),
            12.,
            SUB,
            MID,
            true,
        );
        if c.hit([x + 255., y, 34., 32.]) {
            a.screen.selected = None
        }
        c.txt(x + 272., y + 16., "×", 18., SUB, MID, true);
    } else {
        c.txt(
            x + 13.,
            y + 21.,
            if t.runs.iter().any(Option::is_some) {
                tr!("tactics.runs", n = percent(t.practice * 10))
            } else {
                tr!("tactics.lineup").into()
            },
            14.,
            INK,
            LEFT,
            true,
        );
        c.txt(
            x + 13.,
            y + 40.,
            tr!("tactics.hint_click"),
            13.,
            SUB,
            LEFT,
            false,
        );
        c.txt(
            x + 13.,
            y + 56.,
            tr!("tactics.hint_drag"),
            13.,
            SUB,
            LEFT,
            false,
        );
    }
}
fn numbers(c: &Canvas, a: &mut AppState, x: f32) {
    let m = &a.g.live;
    let stats = |s: usize| {
        [
            if m.time > 0 {
                m.possession[s] as f32 * 100. / m.time as f32
            } else {
                50.
            },
            m.shots[s] as f32,
            m.xg[s],
            m.passes[s] as f32,
            m.fouls[s] as f32,
            m.stats[s].iter().map(|p| p.yellow as f32).sum(),
            m.stats[s].iter().filter(|p| p.sent).count() as f32,
            m.stats[s].iter().map(|p| p.meters / 1000.).sum(),
        ]
    };
    if let Some(i) = c.group(
        [x, 141., 289., 36.],
        &[tr!("stats.overview"), tr!("stats.restarts")],
        a.screen.stat_tab,
    ) {
        a.screen.stat_tab = i;
    }
    let mut l = stats(0);
    let mut r = stats(1);
    let restarts = a.screen.stat_tab == 1;
    if restarts {
        for (i, _) in crate::restarts::EVENTS.iter().enumerate() {
            let count = |s: usize| m.stats[s].iter().map(|p| p.restarts[i] as f32).sum();
            l[i] = count(0);
            r[i] = count(1);
        }
    }
    for (i, key) in [
        tr!("stats.possession"),
        tr!("stats.shots"),
        tr!("stats.xg"),
        tr!("stats.passes"),
        tr!("stats.fouls"),
        tr!("stats.yellow"),
        tr!("stats.red"),
        tr!("stats.distance"),
    ]
    .iter()
    .enumerate()
    {
        let key = if restarts {
            let Some(name) = [
                "stats.free_kicks",
                "stats.penalties",
                "stats.corners",
                "stats.throw_ins",
                "stats.headers",
            ]
            .get(i) else {
                break;
            };
            tr!(name)
        } else {
            key
        };
        let y = 204. + i as f32 * if restarts { 87. } else { 54. };
        let value = |n: f32| match if restarts { 0 } else { i } {
            2 => dec(n, 2),
            7 => dec(n, 1),
            _ => format!("{n:.0}"),
        };
        c.txt(x, y, value(l[i]), 15., LIME, LEFT, true);
        c.txt(x + 144., y, key, 14., INK, MID, false);
        c.txt(x + 289., y, value(r[i]), 15., BLUE, RIGHT, true);
        if l[i] + r[i] == 0. {
            c.fill([x, y + 18., 289., 5.], EDGE, 2.);
            continue;
        }
        let len = 285. * l[i] / (l[i] + r[i]);
        c.fill([x, y + 18., len, 5.], LIME, 2.);
        c.fill([x + len + 4., y + 18., 285. - len, 5.], BLUE, 2.);
    }
    c.txt(
        x + 144.,
        c.h - 108.,
        tr!("match.crowd", n = whole(m.crowd as i64)),
        14.,
        SUB,
        MID,
        false,
    );
    if c.btn(
        [x, c.h - 79., 289., 40.],
        tr!("stats.open_training"),
        m.time == 5400,
    ) {
        a.running = false;
        a.screen.page = tab::TRAINING;
        a.screen.selected_round = None;
    }
}
fn ticker(c: &Canvas, a: &mut AppState, x: f32) {
    let m = &a.g.live;
    if m.log.is_empty() {
        c.txt(x, 165., tr!("ticker.empty"), 15., SUB, LEFT, false);
    }
    let n = ((c.h - 220.) / 47.) as usize;
    for (i, e) in m
        .log
        .iter()
        .rev()
        .skip(a.screen.log_offset)
        .take(n)
        .enumerate()
    {
        let y = 154. + i as f32 * 47.;
        c.txt(
            x,
            y,
            tr!("unit.minutes", n = e.second.div_ceil(60)),
            14.,
            SUB,
            LEFT,
            true,
        );
        c.txt(x + 42., y, e.label(), 14., KIT[e.side], LEFT, true);
        let detail = e.detail(&a.g.teams[m.ids[e.side]]);
        c.txt(x + 42., y + 17., detail, 14., INK, LEFT, false);
    }
    if c.btn([x, c.h - 70., 136., 34.], tr!("ticker.newer"), false) {
        a.screen.log_offset = a.screen.log_offset.saturating_sub(n)
    }
    if c.btn([x + 153., c.h - 70., 136., 34.], tr!("ticker.older"), false)
        && a.screen.log_offset + n < m.log.len()
    {
        a.screen.log_offset += n
    }
}
