use crate::{AppState, model::*, pitch::*};
use bevy_egui::egui::{self, Color32 as C, *};
mod career;
mod heatmap;
mod matchday;
mod menu;
use crate::preferences::Page;
mod office;
mod profile;
mod training;
const BG: C = C::from_rgb(13, 18, 24);
const CARD: C = C::from_rgb(23, 30, 39);
const BAR: C = C::from_rgb(33, 43, 55);
const EDGE: C = C::from_rgb(48, 60, 74);
const INK: C = C::from_rgb(241, 246, 250);
const SUB: C = C::from_rgb(160, 175, 190);
const LIME: C = C::from_rgb(192, 244, 98);
const BLUE: C = C::from_rgb(112, 188, 255);
const ORANGE: C = C::from_rgb(255, 182, 91);
const RED: C = C::from_rgb(255, 115, 103);
const KIT: [C; 2] = [LIME, BLUE];
const LEFT: Align2 = Align2::LEFT_CENTER;
const MID: Align2 = Align2::CENTER_CENTER;
const RIGHT: Align2 = Align2::RIGHT_CENTER;
type Box2 = [f32; 4];

pub struct Screen {
    pub page: usize,
    nation: usize,
    european: bool,
    euro_round: usize,
    reserve_page: usize,
    metric: usize,
    training_tab: usize,
    extra: [bool; 2],
    trainee: usize,
    ability: usize,
    layer: usize,
    state: usize,
    detail: usize,
    bench: usize,
    pub profiles: bool,
    attribute: usize,
    stat_tab: usize,
    selected_round: Option<usize>,
    pub panel: usize,
    fonts: bool,
    selected: Option<(usize, usize)>,
    drag: Option<usize>,
    heat: bool,
    comparison: bool,
    change: Option<usize>,
    map_mode: usize,
    heat_side: usize,
    player: usize,
    half: usize,
    phase: usize,
    div: usize,
    round: usize,
    tab: usize,
    roster: usize,
    sort: usize,
    reverse: bool,
    log_offset: usize,
    job: Option<usize>,
}
impl Screen {
    pub fn preview(&mut self, mode: &str) {
        match mode {
            "career" => self.page = 5,
            "europe" => {
                self.page = 2;
                self.european = true;
                self.euro_round = 0;
            }
            "groups" | "trend" | "growth" => {
                self.page = 4;
                self.training_tab = match mode {
                    "groups" => 1,
                    "trend" => 2,
                    _ => 3,
                };
                self.trainee = 5;
            }
            "performance" | "load" => {
                self.page = 1;
                self.profiles = true;
                self.detail = if mode == "load" { 2 } else { 1 };
                self.attribute = 15;
            }
            "events" => {
                self.panel = 3;
                self.heat = true;
                self.layer = 3;
            }
            _ => {}
        }
    }
    pub fn show_comparison(&mut self) {
        self.panel = 3;
        self.heat = true;
        self.comparison = true;
    }
    pub fn new(g: &Game) -> Self {
        Self {
            page: 0,
            nation: if g.europe.is_some() { g.league() } else { 0 },
            european: g.continental(),
            euro_round: g.europe.as_ref().map_or(0, |e| e.results.len().min(16)),
            reserve_page: 0,
            metric: 0,
            training_tab: 0,
            extra: g
                .week()
                .0
                .map(|d| crate::training::DRILLS[6..].contains(&d)),
            trainee: 0,
            ability: 0,
            layer: 0,
            state: 0,
            detail: 0,
            bench: 0,
            profiles: false,
            attribute: 0,
            stat_tab: 0,
            selected_round: None,
            panel: 0,
            fonts: false,
            selected: None,
            drag: None,
            heat: false,
            comparison: false,
            change: None,
            map_mode: 1,
            heat_side: g.side(),
            player: g.teams[g.manager].players.len(),
            half: 0,
            phase: 0,
            div: g.league(),
            round: g.day,
            tab: 0,
            roster: g.side(),
            sort: 0,
            reverse: false,
            log_offset: 0,
            job: None,
        }
    }
}
struct Canvas<'a> {
    pro: bool,
    ctx: &'a Context,
    p: Painter,
    k: f32,
    w: f32,
    h: f32,
    mouse: Pos2,
    click: bool,
    down: bool,
    release: bool,
}
impl Canvas<'_> {
    fn pos(&self, x: f32, y: f32) -> Pos2 {
        pos2(x * self.k, y * self.k)
    }
    fn rect(&self, [x, y, w, h]: Box2) -> Rect {
        Rect::from_min_size(self.pos(x, y), vec2(w, h) * self.k)
    }
    fn fill(&self, b: Box2, c: C, r: f32) {
        self.p.rect_filled(self.rect(b), (r * self.k) as u8, c);
    }
    fn line(&self, x: f32, y: f32, x2: f32, y2: f32, c: C, d: f32) {
        self.p.line_segment(
            [self.pos(x, y), self.pos(x2, y2)],
            Stroke::new(d * self.k, c),
        );
    }
    fn dot(&self, x: f32, y: f32, r: f32, c: C) {
        self.p.circle_filled(self.pos(x, y), r * self.k, c);
    }
    fn poly(&self, pts: &[(f32, f32)], c: C) {
        self.p.add(Shape::convex_polygon(
            pts.iter().map(|(x, y)| self.pos(*x, *y)).collect(),
            c,
            Stroke::NONE,
        ));
    }
    #[allow(clippy::too_many_arguments)] // A text draw combines position, type and alignment.
    fn txt(&self, x: f32, y: f32, s: impl ToString, size: f32, c: C, a: Align2, bold: bool) {
        let family = if bold {
            FontFamily::Name("bold".into())
        } else {
            FontFamily::Proportional
        };
        self.p.text(
            self.pos(x, y),
            a,
            s.to_string(),
            FontId::new(size * self.k, family),
            c,
        );
    }
    fn label(&self, x: f32, y: f32, s: impl ToString) {
        self.txt(x, y, s, 12., SUB, LEFT, true)
    }
    fn over(&self, b: Box2) -> bool {
        if self.rect(b).contains(self.mouse) {
            self.ctx.set_cursor_icon(CursorIcon::PointingHand);
            true
        } else {
            false
        }
    }
    fn hit(&self, b: Box2) -> bool {
        self.over(b) && self.click
    }
    fn btn(&self, b: Box2, s: impl ToString, active: bool) -> bool {
        let [x, y, w, h] = b;
        let over = self.over(b);
        self.fill(
            b,
            if active {
                LIME
            } else if over {
                EDGE
            } else {
                BAR
            },
            7.,
        );
        self.txt(
            x + w / 2.,
            y + h / 2.,
            s,
            14.,
            if active { BG } else { INK },
            MID,
            true,
        );
        over && self.click
    }
    fn group(&self, b: Box2, items: &[&str], value: usize) -> Option<usize> {
        let [x, y, w, h] = b;
        self.fill(b, BG, 8.);
        let width = (w - 6.) / items.len() as f32;
        let mut pick = None;
        for (i, t) in items.iter().enumerate() {
            let cell = [x + 3. + width * i as f32, y + 3., width, h - 6.];
            let hot = self.over(cell);
            if value == i || hot {
                self.fill(cell, if value == i { EDGE } else { BAR }, 6.)
            }
            self.txt(
                cell[0] + width / 2.,
                y + h / 2.,
                t,
                13.,
                if i == value { LIME } else { SUB },
                MID,
                true,
            );
            if hot && self.click {
                pick = Some(i)
            }
        }
        pick
    }
    fn tabs(&self, b: Box2, items: &[&str], value: &mut usize) {
        let [x, y, w, h] = b;
        let step = w / items.len() as f32;
        for (i, t) in items.iter().enumerate() {
            let x = x + step * i as f32;
            let over = self.over([x, y, step, h]);
            if self.click && over {
                *value = i;
            }
            self.txt(
                x + step / 2.,
                y + h / 2.,
                t,
                15.,
                if i == *value {
                    LIME
                } else if over {
                    INK
                } else {
                    SUB
                },
                MID,
                true,
            );
            if i == *value {
                self.fill([x + 9., y + h - 2., step - 18., 2.], LIME, 1.);
            }
        }
    }
    fn club(&self, id: usize) -> &'static str {
        if self.pro {
            crate::europe::name(id)
        } else {
            CLUBS[id]
        }
    }
    fn crest(&self, x: f32, y: f32, r: f32, id: usize, c: C) {
        let shield = |size: f32, col| {
            let pts = [
                (-0.88, -0.86),
                (0., -1.),
                (0.88, -0.86),
                (0.80, 0.22),
                (0.59, 0.58),
                (0., 1.),
                (-0.59, 0.58),
                (-0.80, 0.22),
            ];
            self.poly(&pts.map(|(a, b)| (x + a * size, y + b * size)), col)
        };
        if id.is_multiple_of(2) {
            shield(r, c);
            shield(r * 0.88, BG);
            for j in -1..=1 {
                let dx = x + j as f32 * r * 0.36;
                self.fill(
                    [
                        dx - r * 0.105,
                        y + 0.02 * r,
                        0.21 * r,
                        if j == 0 { 0.62 * r } else { 0.4 * r },
                    ],
                    c,
                    0.,
                );
            }
            self.txt(
                x,
                y - r * 0.36,
                self.club(id).split_whitespace().next().unwrap(),
                r * 0.51,
                c,
                MID,
                true,
            );
        } else {
            self.dot(x, y, r, c);
            self.dot(x, y, r * 0.88, BG);
            self.dot(x, y, r * 0.77, c);
            self.poly(
                &[
                    (x - r * 0.72, y + r * 0.22),
                    (x, y - r * 0.62),
                    (x + r * 0.72, y + r * 0.22),
                ],
                BG,
            );
            self.poly(
                &[
                    (x - r * 0.56, y + r * 0.4),
                    (x, y - r * 0.19),
                    (x + r * 0.56, y + r * 0.4),
                ],
                c,
            );
            self.txt(
                x,
                y + r * 0.33,
                self.club(id).split_whitespace().next().unwrap(),
                r * 0.42,
                BG,
                MID,
                true,
            );
        }
    }
}
fn fonts(ctx: &Context) {
    let mut defs = FontDefinitions::default();
    let mut family = defs.families[&FontFamily::Proportional].clone();
    if let Ok(bytes) = std::fs::read("/System/Library/Fonts/Supplemental/Arial Bold.ttf") {
        defs.font_data
            .insert("arial-b".into(), FontData::from_owned(bytes).into());
        family.insert(0, "arial-b".into());
    }
    defs.families
        .insert(FontFamily::Name("bold".into()), family);
    ctx.set_fonts(defs);
}
pub fn render(ctx: &Context, a: &mut AppState, texture: TextureId) {
    if !a.screen.fonts {
        fonts(ctx);
        a.screen.fonts = true;
        ctx.request_repaint();
        return;
    }
    let size = ctx.content_rect().size();
    let k = (size.x / 1160.).min(size.y / 774.).max(0.1);
    let (mouse, click, down, release, space) = ctx.input(|i| {
        (
            i.pointer.hover_pos().unwrap_or(Pos2::ZERO),
            i.pointer.primary_clicked(),
            i.pointer.primary_pressed(),
            i.pointer.primary_released(),
            i.key_pressed(Key::Space),
        )
    });
    let c = Canvas {
        pro: a.g.europe.is_some(),
        ctx,
        p: ctx.layer_painter(LayerId::background()),
        w: size.x / k,
        h: size.y / k,
        k,
        mouse,
        click,
        down,
        release,
    };
    let (w, h) = (c.w, c.h);
    c.fill([0., 0., w, h], BG, 0.);
    if ctx.input(|i| i.key_pressed(Key::Escape)) {
        a.screen.drag = None;
        a.menu(match a.desktop.page {
            Page::Play => Page::Home,
            Page::Home | Page::Season => Page::Play,
            _ => Page::Home,
        });
    }
    if a.desktop.page != Page::Play {
        menu::show(&c, a, texture);
        return;
    }
    c.fill([0., 0., w, 61.], CARD, 0.);
    for i in 0..3 {
        let x = 22. + i as f32 * 10.;
        c.poly(
            &[(x, 43.), (x + 9., 18.), (x + 17., 18.), (x + 8., 43.)],
            LIME,
        );
    }
    c.txt(69., 31., "PLATZELF", 21., INK, LEFT, true);
    if c.hit([10., 4., 191., 53.]) {
        a.menu(Page::Home);
        return;
    }
    for y in [26., 31., 36.] {
        c.line(180., y, 194., y, SUB, 1.8);
    }
    let old = a.screen.page;
    c.tabs(
        [214., 0., 663., 61.],
        &[
            "Spieltag", "Kader", "Liga", "Verein", "Training", "Karriere",
        ],
        &mut a.screen.page,
    );
    if old != a.screen.page {
        a.running = false;
        a.screen.selected = None;
        a.screen.drag = None;
    }
    let id = a.g.manager;
    c.crest(w - 241., 31., 16., id, KIT[a.g.side()]);
    c.txt(w - 214., 30., c.club(id), 15., INK, LEFT, true);
    c.line(w - 96., 21., w - 96., 41., EDGE, 1.);
    c.txt(
        w - 22.,
        31.,
        format!("{}/{}", a.g.year, (a.g.year + 1) % 100),
        14.,
        SUB,
        RIGHT,
        true,
    );
    match a.screen.page {
        0 => matchday::show(&c, a, texture, space),
        1 => office::squad(&c, a),
        2 => office::league(&c, a),
        3 => office::club(&c, a),
        4 => training::show(&c, a),
        _ => career::show(&c, a),
    }
    if release {
        a.screen.drag = None
    }
    if !a.error.is_empty() {
        c.fill([0., h - 32., w, 32.], RED, 0.);
        c.txt(12., h - 16., &a.error, 14., BG, LEFT, true);
    }
    if !a.running {
        a.save()
    }
}
