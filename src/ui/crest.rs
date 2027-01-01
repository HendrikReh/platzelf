//! Club crests are drawn, not painted: a shape, a pattern, two colours and a letter.
use super::*;

const PALETTE: [[u8; 3]; 14] = [
    [214, 48, 49],
    [30, 90, 200],
    [250, 205, 60],
    [24, 130, 78],
    [240, 242, 245],
    [28, 32, 40],
    [120, 60, 160],
    [240, 130, 40],
    [100, 180, 235],
    [130, 24, 44],
    [16, 52, 104],
    [0, 150, 150],
    [150, 110, 60],
    [192, 244, 98],
];
fn hash(id: usize, salt: usize) -> usize {
    let mut v = (id * 131 + salt * 977 + 11) as u32;
    v ^= v >> 7;
    v = v.wrapping_mul(2654435761);
    v ^= v >> 13;
    v = v.wrapping_mul(1597334677);
    (v >> 11) as usize
}
/// Main and second colour of a club.
pub fn colors(id: usize) -> [C; 2] {
    let rgb = |i: usize| {
        let [r, g, b] = PALETTE[i];
        C::from_rgb(r, g, b)
    };
    if id == 0 {
        return [rgb(13), rgb(5)];
    }
    let first = hash(id, 1) % 13;
    // Pair a colour only with one that stands out from it.
    let partners: &[usize] = match first {
        2 | 4 | 7 | 8 => &[5, 10, 9, 0, 3],
        5 => &[4, 2, 0, 7],
        _ => &[4, 4, 2, 5, 4],
    };
    let second = partners[hash(id, 2) % partners.len()];
    [rgb(first), rgb(if second == first { 5 } else { second })]
}
type Shape2 = Vec<(f32, f32)>;
/// Cut a convex shape along a x + b y <= c.
fn cut(shape: &[(f32, f32)], a: f32, b: f32, c: f32) -> Shape2 {
    let mut out = vec![];
    for (i, &p) in shape.iter().enumerate() {
        let q = shape[(i + 1) % shape.len()];
        let (u, v) = (a * p.0 + b * p.1 - c, a * q.0 + b * q.1 - c);
        if u <= 0. {
            out.push(p);
        }
        if (u < 0. && v > 0.) || (u > 0. && v < 0.) {
            let t = u / (u - v);
            out.push((p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t));
        }
    }
    out
}
fn band(shape: &[(f32, f32)], a: f32, b: f32, from: f32, to: f32) -> Shape2 {
    cut(&cut(shape, a, b, to), -a, -b, -from)
}
fn outline(kind: usize) -> Shape2 {
    let round = |n: usize, turn: f32| {
        (0..n)
            .map(|i| {
                let a = turn + i as f32 / n as f32 * std::f32::consts::TAU;
                (a.cos(), a.sin())
            })
            .collect()
    };
    match kind {
        0 => vec![
            (-0.86, -0.92),
            (0.86, -0.92),
            (0.84, 0.12),
            (0.62, 0.56),
            (0., 1.),
            (-0.62, 0.56),
            (-0.84, 0.12),
        ],
        1 => round(28, 0.),
        2 => round(6, std::f32::consts::FRAC_PI_6),
        _ => vec![
            (-0.8, -0.95),
            (0.8, -0.95),
            (0.88, -0.2),
            (0.8, 0.95),
            (-0.8, 0.95),
            (-0.88, -0.2),
        ],
    }
}
impl Canvas<'_> {
    pub fn crest(&self, x: f32, y: f32, r: f32, id: usize) {
        let [main, second] = colors(id);
        let kind = [0, 0, 1, 1, 0, 2, 3][hash(id, 3) % 7];
        let full = outline(kind);
        let draw = |shape: &[(f32, f32)], size: f32, c: C| {
            if shape.len() > 2 {
                let pts: Vec<_> = shape
                    .iter()
                    .map(|(a, b)| (x + a * size, y + b * size))
                    .collect();
                self.poly(&pts, c);
            }
        };
        draw(&full, r, second);
        let s = r * if r < 14. { 0.86 } else { 0.9 };
        draw(&full, s, main);
        match if id == 0 { 6 } else { hash(id, 4) % 8 } {
            0 => draw(&cut(&full, 1., 0., 0.), s, second),
            1 => {
                for k in [-1., 1.] {
                    draw(
                        &band(&full, 1., 0., k * 0.42 - 0.15, k * 0.42 + 0.15),
                        s,
                        second,
                    );
                }
            }
            2 => draw(&band(&full, 0., 1., -0.2, 0.24), s, second),
            3 => draw(&band(&full, 0.7, 0.7, -0.2, 0.2), s, second),
            4 => {
                draw(&cut(&cut(&full, 1., 0., 0.), 0., 1., 0.), s, second);
                draw(&cut(&cut(&full, -1., 0., 0.), 0., -1., 0.), s, second);
            }
            5 => {
                for k in [-0.62, 0., 0.62] {
                    draw(&band(&full, 0., 1., k - 0.12, k + 0.12), s, second);
                }
            }
            6 => {
                // A chevron like a gabled roof.
                for side in [-1., 1.] {
                    let half = cut(&full, side, 0., 0.);
                    draw(&band(&half, side * 0.62, 0.78, 0.18, 0.5), s, second);
                }
            }
            _ => {}
        }
        if r >= 13. {
            let mut words = self.club(id).split_whitespace().rev();
            let letter = words
                .next()
                .and_then(|w| w.chars().next())
                .map_or(String::new(), |c| c.to_string());
            self.dot(x, y - 0.04 * r, r * 0.46, second);
            self.dot(x, y - 0.04 * r, r * 0.4, main);
            self.p.text(
                self.pos(x, y - 0.04 * r),
                MID,
                letter,
                FontId::new(r * 0.56 * self.k, FontFamily::Name("bold".into())),
                if main == colors_ink(main) { BG } else { INK },
            );
        }
    }
}
/// The colour itself when it is bright enough to need dark lettering, black otherwise.
fn colors_ink(c: C) -> C {
    let light = 0.3 * f32::from(c.r()) + 0.59 * f32::from(c.g()) + 0.11 * f32::from(c.b());
    if light > 135. { c } else { C::BLACK }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn neighbours_in_a_table_wear_different_colours() {
        let mut seen = std::collections::HashSet::new();
        for id in 0..180 {
            let [a, b] = colors(id);
            assert_ne!(a, b, "{id}");
            seen.insert((a.to_array(), b.to_array()));
        }
        assert!(seen.len() > 25);
    }
}
