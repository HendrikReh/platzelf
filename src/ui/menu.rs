use super::*;
use crate::{preferences::Page, text::Lang};

fn backdrop(c: &Canvas, texture: TextureId) {
    let h = c.h.min(c.w * 0.68);
    let w = h * 122. / 80.;
    let x = c.w * 0.93 - w * 0.90;
    let y = (c.h - h) * 0.5;
    c.p.add(
        egui::epaint::RectShape::filled(c.rect([x, y, w, h]), 0, C::WHITE)
            .with_texture(texture, Rect::from_min_max(pos2(0., 0.), pos2(1., 1.))),
    );
    // Keep the text column opaque while the pitch opens out to the right.
    let mut mesh = egui::Mesh::default();
    for (i, (left, alpha)) in [(0., 255), (0.35, 249), (0.52, 126), (0.76, 44), (1., 65)]
        .into_iter()
        .enumerate()
    {
        let tint = C::from_rgba_unmultiplied(13, 18, 24, alpha);
        mesh.colored_vertex(c.pos(c.w * left, 0.), tint);
        mesh.colored_vertex(c.pos(c.w * left, c.h), tint);
        if i > 0 {
            let v = i as u32 * 2;
            mesh.add_triangle(v - 2, v - 1, v);
            mesh.add_triangle(v - 1, v + 1, v);
        }
    }
    c.p.add(mesh);
}
pub fn show(c: &Canvas, a: &mut AppState, texture: TextureId) {
    backdrop(c, texture);
    let page = a.desktop.page;
    let y = c.h * 0.5 - 258.;
    if page == Page::Home {
        home(c, a);
    } else if page == Page::NewGame {
        c.fill([0., 0., c.w, c.h], C::from_black_alpha(126), 0.);
        let (x, y) = (c.w * 0.5 - 556., c.h * 0.5 - 366.);
        c.fill([x, y, 1112., 718.], CARD, 18.);
        c.txt(x + 34., y + 43., tr!("start.title"), 29., INK, LEFT, true);
        c.line(x + 34., y + 78., x + 1078., y + 78., EDGE, 1.);
        if c.btn([x + 976., y + 24., 102., 36.], tr!("common.back"), false) {
            a.screen.page = tab::CAREER;
            a.menu(if a.fresh { Page::Home } else { Page::Play });
            return;
        }
        start::show(c, a, [x + 34., y + 98., 1044., 594.]);
    } else {
        c.fill([0., 0., c.w, c.h], C::from_black_alpha(126), 0.);
        let wide = matches!(page, Page::Farewell | Page::Hall);
        let height = match page {
            Page::Settings | Page::Farewell | Page::Hall => 628.,
            _ => 516.,
        };
        let w = if wide { 820. } else { 632. };
        let x = c.w * 0.5 - w / 2.;
        let y = y - (height - 516.) / 2.;
        c.fill([x, y, w, height], CARD, 18.);
        let title = match page {
            Page::About => tr!("menu.about"),
            Page::Settings => tr!("menu.settings"),
            Page::Season => tr!("menu.review"),
            Page::Farewell => tr!("farewell.title"),
            Page::Hall => tr!("hall.title"),
            _ => tr!("menu.quit_title"),
        };
        c.txt(x + 34., y + 47., title, 29., INK, LEFT, true);
        c.line(x + 34., y + 87., x + w - 34., y + 87., EDGE, 1.);
        let back = if page == Page::Season || wide && !a.fresh {
            Page::Play
        } else {
            Page::Home
        };
        if c.btn(
            [x + w - 136., y + 29., 102., 36.],
            tr!("common.back"),
            false,
        ) {
            a.menu(back);
            return;
        }
        match page {
            Page::Settings => settings(c, a, x + 34., y + 109.),
            Page::About => {
                for (i, (key, val)) in [
                    (tr!("menu.version"), env!("CARGO_PKG_VERSION").to_string()),
                    (tr!("menu.copyright"), tr!("menu.copyright_value").into()),
                    (
                        tr!("menu.system"),
                        format!("{} · {}", std::env::consts::OS, std::env::consts::ARCH),
                    ),
                    (tr!("menu.graphics"), a.desktop.gpu.clone()),
                    (tr!("menu.output"), a.desktop.resolution.clone()),
                    (tr!("menu.technology"), tr!("menu.technology_value").into()),
                    (tr!("menu.stadium"), tr!("menu.stadium_value").into()),
                ]
                .iter()
                .enumerate()
                {
                    let top = y + 124. + i as f32 * 46.;
                    c.txt(x + 34., top, key, 16., SUB, LEFT, false);
                    c.txt(x + 598., top, val, 16., INK, RIGHT, true);
                }
                c.line(x + 34., y + 431., x + 598., y + 431., EDGE, 1.);
                c.txt(
                    x + 34.,
                    y + 468.,
                    tr!("menu.fictional"),
                    15.,
                    LIME,
                    LEFT,
                    true,
                );
            }
            Page::Season => review(c, a, x, y),
            Page::Farewell => legacy::farewell(c, a, [x + 34., y + 106., w - 68., 490.]),
            Page::Hall => legacy::hall(c, &a.hall, [x + 34., y + 106., w - 68., 490.]),
            Page::Exit => {
                let m = &a.g.live;
                for (s, &id) in m.ids.iter().enumerate() {
                    let cx = x + 155. + 322. * s as f32;
                    c.crest(cx, y + 169., 39., id);
                    c.txt(cx, y + 239., c.club(id), 20., INK, MID, true);
                }
                c.txt(
                    x + 316.,
                    y + 166.,
                    format!("{}  :  {}", m.score[0], m.score[1]),
                    42.,
                    INK,
                    MID,
                    true,
                );
                c.txt(
                    x + 316.,
                    y + 213.,
                    format!("{:02}:{:02}", m.time / 60, m.time % 60),
                    16.,
                    SUB,
                    MID,
                    false,
                );
                c.txt(x + 316., y + 306., a.g.competition(), 17., SUB, MID, true);
                let safe = !a.dirty && !a.locked;
                let status = if !safe {
                    tr!("menu.not_saved")
                } else if a.path.exists() {
                    tr!("menu.saved")
                } else {
                    tr!("menu.no_save")
                };
                c.txt(
                    x + 316.,
                    y + 360.,
                    status,
                    16.,
                    if safe { LIME } else { ORANGE },
                    MID,
                    true,
                );
                if c.btn(
                    [x + 34., y + 428., 269., 52.],
                    tr!("menu.keep_playing"),
                    false,
                ) {
                    a.menu(Page::Play);
                }
                if c.btn(
                    [x + 329., y + 428., 269., 52.],
                    if a.dirty {
                        tr!("menu.save_again")
                    } else {
                        tr!("menu.quit_now")
                    },
                    true,
                ) {
                    a.save();
                    a.desktop.quit = !a.dirty;
                }
            }
            _ => {}
        }
    }
    if !a.desktop.notice.is_empty() || !a.error.is_empty() {
        c.fill([0., c.h - 35., c.w, 35.], BG, 0.);
        c.txt(
            c.w / 2.,
            c.h - 17.,
            if a.error.is_empty() {
                &a.desktop.notice
            } else {
                &a.error
            },
            14.,
            ORANGE,
            MID,
            true,
        );
    }
}
fn home(c: &Canvas, a: &mut AppState) {
    let team = &a.g.teams[a.g.manager];
    let h = c.h.min(c.w * 0.68);
    let scale = h / 80.;
    let right = c.w * 0.93 + (113.5 - 122. * 0.90) * scale;
    for (slot, &id) in a.g.live.line[a.g.side()].iter().enumerate() {
        let Some(p) = team.players.get(id) else {
            continue;
        };
        let [dx, dy] = base(team.shape, slot, 0);
        let x = right - dx * scale;
        let y = c.h * 0.5 + (dy - 34.) * scale;
        c.dot(x + 1., y + 4., 21., C::from_black_alpha(96));
        c.dot(x, y, 21., BG);
        c.dot(x, y, 18., if slot == 0 { ORANGE } else { LIME });
        c.txt(x, y, p.shirt, 17., BG, MID, true);
        c.fill([x - 47., y + 26., 94., 24.], C::from_black_alpha(148), 5.);
        c.txt(x, y + 38., &p.name, 13., INK, MID, true);
    }
    let x = c.w * 0.065;
    let y = c.h * 0.5 - 294.;
    for i in 0..3 {
        let l = x + 26. * i as f32;
        c.poly(
            &[(l, y + 60.), (l + 22., y), (l + 42., y), (l + 20., y + 60.)],
            LIME,
        );
    }
    c.txt(x - 3., y + 123., tr!("app.logo"), 66., INK, LEFT, true);
    c.txt(x, y + 176., tr!("app.genre"), 15., LIME, LEFT, true);
    c.fill([x, y + 232., 382., 91.], CARD, 12.);
    c.crest(x + 47., y + 278., 25., a.g.manager);
    c.txt(x + 91., y + 263., c.club(a.g.manager), 21., INK, LEFT, true);
    c.txt(
        x + 91.,
        y + 294.,
        format!("{}  ·  {}", a.g.league_name(), season(a.g.year)),
        14.,
        SUB,
        LEFT,
        false,
    );
    let resume = !a.fresh;
    if c.btn(
        [x, y + 342., 382., 55.],
        if resume {
            tr!("menu.resume")
        } else {
            tr!("menu.start")
        },
        true,
    ) || c.ctx.input(|i| i.key_pressed(Key::Enter))
    {
        a.menu(if resume { Page::Play } else { Page::NewGame });
    }
    if c.btn([x, y + 408., 382., 49.], tr!("menu.choose_career"), false) {
        a.screen.page = tab::CAREER;
        a.screen.peeks = None;
        a.menu(Page::Play);
    }
    if c.btn([x, y + 468., 185., 46.], tr!("menu.settings"), false) {
        a.menu(Page::Settings);
    }
    if c.btn([x + 197., y + 468., 185., 46.], tr!("menu.about"), false) {
        a.menu(Page::About);
    }
    if c.btn([x, y + 537., 148., 39.], tr!("menu.quit"), false) {
        a.menu(Page::Exit);
    }
    c.txt(
        x + 382.,
        y + 557.,
        tr!("menu.version_number", n = env!("CARGO_PKG_VERSION")),
        14.,
        INK,
        RIGHT,
        true,
    );
}
fn settings(c: &Canvas, a: &mut AppState, x: f32, y: f32) {
    let p = &mut a.desktop.prefs;
    let old = *p;
    c.label(x, y + 14., tr!("menu.sound"));
    if let Some(v) = c.group(
        [x + 208., y - 3., 216., 38.],
        &[tr!("common.off"), tr!("common.on")],
        usize::from(p.sound),
    ) {
        p.sound = v == 1;
    }
    if c.btn([x + 436., y - 3., 128., 38.], tr!("menu.test_sound"), false) {
        if p.volume == 0 {
            p.volume = 30;
        }
        p.sound = true;
        a.desktop.preview_sound = true;
    }
    c.txt(x, y + 65., tr!("menu.volume"), 16., INK, LEFT, true);
    if c.btn([x + 208., y + 47., 41., 36.], "−", false) {
        p.volume = p.volume.saturating_sub(5);
    }
    if c.btn([x + 523., y + 47., 41., 36.], "+", false) {
        p.volume = (p.volume + 5).min(100);
    }
    c.fill([x + 262., y + 62., 173., 7.], BG, 3.);
    c.fill(
        [x + 262., y + 62., p.volume as f32 * 1.73, 7.],
        if p.sound { LIME } else { SUB },
        3.,
    );
    if c.hit([x + 262., y + 47., 173., 36.]) {
        p.volume = ((c.mouse.x / c.k - x - 262.) / 1.73)
            .round()
            .clamp(0., 100.) as u8;
    }
    c.txt(x + 509., y + 65., percent(p.volume), 16., INK, RIGHT, true);
    c.txt(x, y + 115., tr!("menu.crowd"), 16., INK, LEFT, true);
    if let Some(v) = c.group(
        [x + 208., y + 96., 356., 38.],
        &[tr!("common.off"), tr!("common.on")],
        usize::from(p.crowd),
    ) {
        p.crowd = v == 1;
    }
    c.line(x, y + 155., x + 564., y + 155., EDGE, 1.);
    c.label(x, y + 188., tr!("menu.display"));
    if let Some(v) = c.group(
        [x + 208., y + 169., 356., 38.],
        &[tr!("menu.window"), tr!("menu.fullscreen")],
        usize::from(p.fullscreen),
    ) {
        p.fullscreen = v == 1;
    }
    c.txt(x, y + 237., tr!("menu.diagonal"), 16., INK, LEFT, true);
    if c.btn([x + 208., y + 219., 41., 36.], "−", false) {
        p.inches = (p.inches - 1).max(14);
    }
    c.txt(
        x + 386.,
        y + 237.,
        tr!("menu.inches", n = p.inches),
        18.,
        LIME,
        MID,
        true,
    );
    if c.btn([x + 523., y + 219., 41., 36.], "+", false) {
        p.inches = (p.inches + 1).min(38);
    }
    let sizes = [14, 16, 24, 27, 32, 38];
    let index = sizes
        .iter()
        .position(|&s| s == p.inches)
        .unwrap_or(usize::MAX);
    if let Some(i) = c.group(
        [x, y + 270., 564., 42.],
        &["14″", "16″", "24″", "27″", "32″", "38″"],
        index,
    ) {
        p.inches = sizes[i];
    }
    c.txt(x, y + 342., &a.desktop.resolution, 15., SUB, LEFT, false);
    c.txt(x, y + 373., tr!("menu.window_hint"), 14., SUB, LEFT, false);
    c.line(x, y + 401., x + 564., y + 401., EDGE, 1.);
    c.label(x, y + 432., tr!("menu.language"));
    if let Some(v) = c.group(
        [x + 208., y + 413., 356., 38.],
        &all([
            "menu.language_auto",
            "menu.language_german",
            "menu.language_english",
        ]),
        p.language.map_or(0, |l| l as usize + 1),
    ) {
        p.language = [None, Some(Lang::De), Some(Lang::En)][v];
        crate::text::set(p.language());
    }
    c.txt(x, y + 482., tr!("menu.hints"), 16., INK, LEFT, true);
    if let Some(v) = c.group(
        [x + 208., y + 463., 356., 38.],
        &[tr!("common.off"), tr!("common.on")],
        usize::from(p.hints),
    ) {
        p.hints = v == 1;
    }
    if old != *p {
        a.remember();
    }
}
fn review(c: &Canvas, a: &mut AppState, x: f32, y: f32) {
    let g = &a.g;
    let table = g.table(g.league());
    let place = table.iter().position(|id| *id == g.manager).unwrap() + 1;
    let team = &g.teams[g.manager];
    let size = table.len();
    let league = g.league();
    let top = league >= 5;
    let outcome = match place {
        1 if top => tr!("review.champion_europe"),
        1 => tr!("review.champion"),
        2 if !top => tr!("review.promoted"),
        _ if (1..=5).contains(&league) && place > size - 2 => tr!("review.relegated"),
        _ if top && place <= 6 => tr!("review.europe"),
        _ => tr!("review.finished"),
    };
    c.crest(x + 73., y + 155., 36., g.manager);
    c.txt(
        x + 140.,
        y + 135.,
        format!("{}   ·   {}", c.club(g.manager), season(g.year)),
        21.,
        INK,
        LEFT,
        true,
    );
    c.txt(x + 140., y + 173., outcome, 17., LIME, LEFT, true);
    for (i, (key, value)) in [
        (tr!("review.place"), place.to_string()),
        (tr!("review.points"), team.points.to_string()),
        (
            tr!("review.record"),
            format!("{} / {} / {}", team.wins, team.draws, team.losses),
        ),
        (tr!("review.goals"), format!("{} : {}", team.gf, team.ga)),
    ]
    .iter()
    .enumerate()
    {
        let left = x + 34. + i as f32 * 143.;
        c.fill([left, y + 221., 134., 85.], BAR, 9.);
        c.label(left + 14., y + 244., key);
        c.txt(left + 14., y + 278., value, 20., INK, LEFT, true);
    }
    let met = place <= g.board.place();
    c.txt(
        x + 34.,
        y + 335.,
        tr!("review.target", target = g.place_text(g.board.place())),
        16.,
        INK,
        LEFT,
        true,
    );
    c.txt(
        x + 598.,
        y + 335.,
        if met {
            tr!("review.target_met")
        } else {
            tr!("review.target_missed")
        },
        16.,
        if met { LIME } else { ORANGE },
        RIGHT,
        true,
    );
    c.txt(
        x + 34.,
        y + 367.,
        tr!("review.champion_is", club = c.club(table[0])),
        16.,
        INK,
        LEFT,
        true,
    );
    if let Some(winner) = g.europe.winners.first() {
        c.txt(
            x + 34.,
            y + 397.,
            tr!("review.europe_winner", club = c.club(*winner)),
            16.,
            SUB,
            LEFT,
            false,
        );
    }
    if let Some(winner) = g.cup.winner() {
        c.txt(
            x + 598.,
            y + 397.,
            tr!("review.cup_winner", club = c.club(winner)),
            16.,
            if winner == g.manager { LIME } else { SUB },
            RIGHT,
            winner == g.manager,
        );
    }
    if c.btn([x + 34., y + 428., 269., 52.], tr!("review.report"), false) {
        a.menu(Page::Play);
    }
    if c.btn([x + 329., y + 428., 269., 52.], tr!("review.next"), true) {
        a.g.next();
        a.screen = Screen::new(&a.g);
        a.screen.fonts = true;
        a.dirty = true;
        a.menu(Page::Play);
    }
}
