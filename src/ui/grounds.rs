//! The club grounds from an angle, with everything that has been built so far.
use super::*;
use crate::grounds::{FACILITIES, Facility, Permit, TOP, price, standard, upkeep, weeks};
use std::{collections::HashMap, sync::OnceLock};

/// Where each building lies in the picture with all parts and in the landscape.
#[derive(serde::Deserialize)]
struct Plan {
    size: [f32; 2],
    view: [f32; 2],
    parts: HashMap<String, [f32; 6]>,
}
fn plan() -> &'static Plan {
    static PLAN: OnceLock<Plan> = OnceLock::new();
    PLAN.get_or_init(|| {
        serde_json::from_str(include_str!("../../assets/grounds/parts.json"))
            .expect("the plan of the grounds is valid")
    })
}
fn key(what: Facility) -> &'static str {
    ["stadium", "academy", "training", "medical", "scouting"][what as usize]
}
pub(super) fn show(c: &Canvas, a: &mut AppState) {
    use Facility::*;
    let t = a.g.club();
    let plan = plan();
    let w = c.w - 40.;
    let [vw, vh] = plan.view;
    let full = w * vh / vw;
    let h = full.min(c.h - 415.);
    let top = 141. + (h - full) / 2.;
    let scale = w / vw;
    let area = [20., 141., w, h];
    let painter = c.p.with_clip_rect(c.rect(area));
    let uv = |x: f32, y: f32, w: f32, h: f32, size: [f32; 2]| {
        Rect::from_min_max(
            pos2(x / size[0], y / size[1]),
            pos2((x + w) / size[0], (y + h) / size[1]),
        )
    };
    painter.add(
        egui::epaint::RectShape::filled(c.rect([20., top, w, full]), 12. * c.k, C::WHITE)
            .with_texture(c.view, uv(0., 0., vw, vh, plan.view)),
    );
    let card = |i: usize| {
        let cw = (w - 40.) / 5.;
        let y = 151. + h;
        [20. + i as f32 * (cw + 10.), y, cw, c.h - y - 20.]
    };
    let mut hot = FACILITIES.iter().position(|&f| c.over(card(f as usize)));
    let mut pins = vec![];
    // From the back to the front.
    for what in [Academy, Training, Stadium, Medical, Scouting] {
        let level = t.grounds.level(what).min(TOP);
        let site = t.grounds.site.is_some_and(|s| s.what == what);
        let names = [
            Some(format!("{}-{level}", key(what))),
            site.then(|| format!("{}-site", key(what))),
        ];
        for (k, name) in names.into_iter().flatten().enumerate() {
            let [x, y, pw, ph, ox, oy] = plan.parts[&name];
            let b = [20. + ox * scale, top + oy * scale, pw * scale, ph * scale];
            painter.add(
                egui::epaint::RectShape::filled(c.rect(b), 0., C::WHITE)
                    .with_texture(c.parts, uv(x, y, pw, ph, plan.size)),
            );
            if k == 0 {
                if c.over(b) && c.over(area) && hot.is_none_or(|h| h != what as usize) {
                    hot = Some(what as usize);
                }
                pins.push((what, [b[0] + b[2] / 2., b[1] + b[3] * 0.5]));
            }
        }
    }
    for (what, [x, y]) in pins {
        if hot == Some(what as usize) {
            c.fill([x - 74., y - 15., 148., 30.], BG, 8.);
            c.txt(x, y, what.name(), 14., LIME, MID, true);
        }
    }
    let cash = tr!("club.cash_now", sum = money(t.money.into()));
    c.fill([32., 153., 232., 30.], BG, 8.);
    let color = if t.money < 0 { ORANGE } else { LIME };
    c.txt(44., 168., cash, 14., color, LEFT, true);
    // Old favourites who came back to work here.
    let (mut x, y) = (32., 91. + h);
    for p in &t.helpers {
        let text = format!("{}  ·  {}", p.name, p.post.name());
        let wide = c.width(&text, 13., true) + 58.;
        c.fill([x, y, wide, 38.], BG, 8.);
        let kit = crest::colors(a.g.manager)[0];
        c.face(
            [x + 4., y + 3., 32., 32.],
            p.face,
            p.nation,
            45,
            Outfit::Coach(kit),
        );
        c.txt(x + 44., y + 19., text, 13., INK, LEFT, true);
        x += wide + 10.;
    }
    let mut build = None;
    for what in FACILITIES {
        let b = card(what as usize);
        let [x, y, cw, ch] = b;
        let level = t.grounds.level(what);
        c.fill(
            b,
            if hot == Some(what as usize) {
                BAR
            } else {
                CARD
            },
            12.,
        );
        c.txt(x + 14., y + 22., what.name(), 16., INK, LEFT, true);
        for i in 0..TOP {
            let dot = c.pos(x + cw - 62. + f32::from(i) * 13., y + 22.);
            let color = if i < level { LIME } else { EDGE };
            c.p.circle_filled(dot, 4.2 * c.k, color);
        }
        let usual = standard(t.tier, what);
        let (own, color) = match level.cmp(&usual) {
            std::cmp::Ordering::Less => (tr!("grounds.behind"), ORANGE),
            std::cmp::Ordering::Equal => (tr!("grounds.usual"), SUB),
            std::cmp::Ordering::Greater => (tr!("grounds.ahead"), BLUE),
        };
        c.txt(x + 14., y + 42., own, 12., color, LEFT, false);
        c.para(
            [x + 14., y + 54., cw - 24., 36.],
            what.effect(level, t.tier),
            13.,
            SUB,
            false,
        );
        c.line(x + 14., y + 96., x + cw - 14., y + 96., EDGE, 1.);
        let by = y + ch - 46.;
        let permit = t.permit(what);
        if let Some(site) = t.grounds.site.filter(|s| s.what == what) {
            c.para(
                [x + 14., y + 106., cw - 24., 54.],
                tr!("grounds.next", effect = what.effect(level + 1, t.tier)),
                13.,
                INK,
                false,
            );
            c.txt(
                x + cw / 2.,
                by + 18.,
                tr!("grounds.building", n = site.weeks),
                14.,
                ORANGE,
                MID,
                true,
            );
            continue;
        }
        if permit == Permit::Finished {
            c.txt(
                x + cw / 2.,
                by + 18.,
                tr!("grounds.finished"),
                14.,
                LIME,
                MID,
                true,
            );
            continue;
        }
        c.para(
            [x + 14., y + 106., cw - 24., 54.],
            tr!("grounds.next", effect = what.effect(level + 1, t.tier)),
            13.,
            INK,
            false,
        );
        let more = upkeep(what, level + 1) - upkeep(what, level);
        for (row, text) in [
            tr!("grounds.time", n = weeks(what, level + 1)),
            tr!("grounds.upkeep", cost = money(more.round() as i64)),
        ]
        .into_iter()
        .enumerate()
        {
            let line = by - 30. + row as f32 * 17.;
            c.txt(x + 14., line, text, 12., SUB, LEFT, false);
        }
        let sum = crate::text::brief(price(what, level + 1).into());
        let button = [x + 14., by, cw - 28., 34.];
        match permit {
            Permit::Ready => {
                if c.btn(button, tr!("grounds.build", sum = sum), true) {
                    build = Some(what);
                }
            }
            Permit::Busy => {
                c.txt(
                    x + cw / 2.,
                    by + 18.,
                    tr!("grounds.busy"),
                    13.,
                    SUB,
                    MID,
                    false,
                );
            }
            _ => {
                c.txt(
                    x + cw / 2.,
                    by + 18.,
                    tr!("grounds.poor", sum = sum),
                    14.,
                    ORANGE,
                    MID,
                    true,
                );
            }
        }
    }
    if let Some(what) = build {
        a.g.build(what);
        a.dirty = true;
    }
}
