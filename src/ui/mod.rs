use crate::{
    AppState,
    model::*,
    pitch::*,
    text::{all, dec, money, percent, season, signed, whole},
};
use bevy_egui::egui::{self, Color32 as C, *};
mod board;
mod career;
mod chronicle;
mod crest;
mod grounds;
mod heatmap;
#[cfg(test)]
pub mod layout;
mod market;
mod matchday;
mod menu;
use crate::preferences::Page;
mod legacy;
mod office;
mod portrait;
mod preview;
mod profile;
mod rivals;
mod start;
mod training;
mod week;
use portrait::Outfit;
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

/// Pages of the main navigation.
pub mod tab {
    pub const WEEK: usize = 0;
    pub const MATCH: usize = 1;
    pub const SQUAD: usize = 2;
    pub const LEAGUE: usize = 3;
    pub const CLUB: usize = 4;
    pub const TRAINING: usize = 5;
    pub const CAREER: usize = 6;
}
/// Rendered images: the stadium from above and the portrait parts.
#[derive(Clone, Copy)]
pub struct Art {
    pub ground: TextureId,
    pub faces: TextureId,
    /// The club grounds from an angle and the buildings on them.
    pub view: TextureId,
    pub parts: TextureId,
}

pub struct Screen {
    pub page: usize,
    european: bool,
    cup: bool,
    cup_round: usize,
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
    /// Squad page: line-up, profiles or transfers.
    pub squad_tab: usize,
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
    /// Which part of the football world the league page shows.
    scope: usize,
    club_tab: usize,
    market_tab: usize,
    /// Player on the negotiation desk, the offer and the last answer.
    candidate: Option<u32>,
    offer: crate::market::Terms,
    answer: Option<(String, C)>,
    release: Option<u32>,
    draft: start::Draft,
    peeks: Option<[Option<career::Peek>; crate::SLOTS]>,
    overwrite: Option<usize>,
    /// Chapter of the chronicle, its page and the season looked at.
    book: usize,
    book_page: usize,
    chapter: Option<usize>,
    /// The button to end the career has been pressed once.
    parting: bool,
}
impl Screen {
    /// Is the page with the club grounds open?
    pub fn on_grounds(&self) -> bool {
        self.page == tab::CLUB && self.club_tab == 1
    }
    pub fn show_comparison(&mut self) {
        self.panel = 3;
        self.heat = true;
        self.comparison = true;
    }
    pub fn new(g: &Game) -> Self {
        Self {
            page: 0,
            european: g.continental(),
            cup: g.midweek && !g.continental(),
            cup_round: g.cup.pairs.len().saturating_sub(1),
            euro_round: g.europe.results.len().min(16),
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
            squad_tab: 0,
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
            round: g.round().unwrap_or(0),
            tab: 0,
            roster: g.side(),
            sort: 0,
            reverse: false,
            log_offset: 0,
            scope: usize::from(g.league() > 5),
            club_tab: 0,
            market_tab: 0,
            candidate: None,
            offer: Default::default(),
            answer: None,
            release: None,
            draft: start::Draft::new(),
            peeks: None,
            overwrite: None,
            book: 0,
            book_page: 0,
            chapter: None,
            parting: false,
        }
    }
}
struct Canvas<'a> {
    faces: TextureId,
    view: TextureId,
    parts: TextureId,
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
    #[cfg(test)]
    limit: std::cell::Cell<Option<Rect>>,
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
        let text = s.to_string();
        #[cfg(test)]
        let copy = text.clone();
        let _area = self.p.text(
            self.pos(x, y),
            a,
            text,
            FontId::new(size * self.k, family),
            c,
        );
        #[cfg(test)]
        layout::TEXTS.with_borrow_mut(|list| list.push((_area, self.limit.get(), copy)));
    }
    /// Width a text will take.
    fn width(&self, s: &str, size: f32, bold: bool) -> f32 {
        let family = if bold {
            FontFamily::Name("bold".into())
        } else {
            FontFamily::Proportional
        };
        let font = FontId::new(size * self.k, family);
        let galley = self.p.layout_no_wrap(s.to_string(), font, INK);
        galley.size().x / self.k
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
        self.bound(Some(b));
        self.txt(
            x + w / 2.,
            y + h / 2.,
            s,
            14.,
            if active { BG } else { INK },
            MID,
            true,
        );
        self.bound(None);
        over && self.click
    }
    /// Wrapped text from the top left corner. Returns its height.
    fn para(&self, [x, y, w, _h]: Box2, s: impl ToString, size: f32, c: C, bold: bool) -> f32 {
        let family = if bold {
            FontFamily::Name("bold".into())
        } else {
            FontFamily::Proportional
        };
        let text = s.to_string();
        #[cfg(test)]
        let copy = text.clone();
        let galley = self
            .p
            .layout(text, FontId::new(size * self.k, family), c, w * self.k);
        let height = galley.size().y / self.k;
        #[cfg(test)]
        layout::TEXTS.with_borrow_mut(|list| {
            let area = Rect::from_min_size(self.pos(x, y), galley.size());
            list.push((area, Some(self.rect([x, y, w + 6., _h])), copy));
        });
        self.p.galley(self.pos(x, y), galley, c);
        height
    }
    /// A labelled value on a small card.
    fn tile(&self, b: Box2, label: impl ToString, value: impl ToString, c: C) {
        let [x, y, _, h] = b;
        self.fill(b, CARD, 9.);
        self.bound(Some(b));
        self.label(x + 13., y + h * 0.3, label);
        self.txt(x + 13., y + h * 0.68, value, 18., c, LEFT, true);
        self.bound(None);
    }
    /// Text drawn while a bound is set has to fit into this box. Checked by tests.
    fn bound(&self, _b: Option<Box2>) {
        #[cfg(test)]
        self.limit.set(_b.map(|b| self.rect(b)));
    }
    fn group(&self, b: Box2, items: &[impl AsRef<str>], value: usize) -> Option<usize> {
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
            self.bound(Some(cell));
            self.txt(
                cell[0] + width / 2.,
                y + h / 2.,
                t.as_ref(),
                13.,
                if i == value { LIME } else { SUB },
                MID,
                true,
            );
            self.bound(None);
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
            self.bound(Some([x, y, step, h]));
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
            self.bound(None);
            if i == *value {
                self.fill([x + 9., y + h - 2., step - 18., 2.], LIME, 1.);
            }
        }
    }
    fn club(&self, id: usize) -> &'static str {
        crate::europe::name(id)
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
pub fn render(ctx: &Context, a: &mut AppState, art: Art) {
    let texture = art.ground;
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
        faces: art.faces,
        view: art.view,
        parts: art.parts,
        pro: a.g.club().pro,
        ctx,
        p: ctx.layer_painter(LayerId::background()),
        w: size.x / k,
        h: size.y / k,
        k,
        mouse,
        click,
        down,
        release,
        #[cfg(test)]
        limit: Default::default(),
    };
    let (w, h) = (c.w, c.h);
    c.fill([0., 0., w, h], BG, 0.);
    if ctx.input(|i| i.key_pressed(Key::Escape)) {
        a.screen.drag = None;
        a.screen.draft.stop();
        a.menu(match a.desktop.page {
            Page::Play => Page::Home,
            Page::Home if a.fresh => Page::Home,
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
    c.txt(69., 31., tr!("app.logo"), 21., INK, LEFT, true);
    if c.hit([10., 4., 191., 53.]) {
        a.menu(Page::Home);
        return;
    }
    for y in [26., 31., 36.] {
        c.line(180., y, 194., y, SUB, 1.8);
    }
    let old = a.screen.page;
    c.tabs(
        [209., 0., 672., 61.],
        &[
            tr!("nav.week"),
            tr!("nav.match"),
            tr!("nav.squad"),
            tr!("nav.league"),
            tr!("nav.club"),
            tr!("nav.training"),
            tr!("nav.career"),
        ],
        &mut a.screen.page,
    );
    if old != a.screen.page {
        a.running = false;
        a.screen.selected = None;
        a.screen.drag = None;
        a.screen.peeks = None;
        a.screen.overwrite = None;
        a.screen.release = None;
    }
    let id = a.g.manager;
    c.crest(w - 241., 31., 16., id);
    c.txt(w - 214., 30., c.club(id), 15., INK, LEFT, true);
    c.line(w - 96., 21., w - 96., 41., EDGE, 1.);
    c.txt(w - 22., 31., season(a.g.year), 14., SUB, RIGHT, true);
    // Without a club there is only one thing to decide.
    if a.g.dismissed.is_some() && a.screen.page != tab::CAREER {
        a.screen.page = tab::WEEK;
    }
    if a.g.ended.is_some() && a.screen.page == tab::MATCH {
        a.screen.page = tab::WEEK;
    }
    match a.screen.page {
        tab::WEEK if a.g.ended.is_some() => legacy::finale(&c, a),
        tab::WEEK => week::show(&c, a),
        tab::MATCH => matchday::show(&c, a, texture, space),
        tab::SQUAD => office::squad(&c, a),
        tab::LEAGUE => office::league(&c, a),
        tab::CLUB => office::club(&c, a),
        tab::TRAINING => training::show(&c, a),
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
