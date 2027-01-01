//! Portraits stacked from the Blender parts in assets/portraits.png. They age with the player.
use super::*;

/// Tiles in the order art/portraits.py renders them.
const SHIRT: usize = 0;
const HEAD: usize = 4;
const FOLD: usize = 7;
const EYES: usize = 9;
const BROW: usize = 12;
const MOUTH: usize = 15;
const HAIR: usize = 18;
const BEARD: usize = 30;
const GLASSES: usize = 42;

const SKIN: [[u8; 3]; 6] = [
    [255, 221, 196],
    [250, 208, 178],
    [238, 188, 148],
    [214, 158, 116],
    [172, 116, 80],
    [120, 80, 56],
];
const TONES: [[u8; 3]; 6] = [
    [40, 32, 30],
    [62, 44, 36],
    [120, 82, 48],
    [158, 112, 64],
    [214, 176, 104],
    [156, 68, 36],
];
const GREY: [u8; 3] = [186, 186, 188];

#[derive(Clone, Copy)]
pub enum Outfit {
    Player(C),
    Coach(C),
}
fn blend(a: [u8; 3], b: [u8; 3], t: f32) -> C {
    let v: [u8; 3] = std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t) as u8);
    C::from_rgb(v[0], v[1], v[2])
}
impl Canvas<'_> {
    pub fn face(&self, [x, y, w, h]: Box2, seed: u32, nation: usize, age: u8, outfit: Outfit) {
        let bits = |shift: u32, n: usize| {
            let mixed = seed.wrapping_mul(2654435761).rotate_left(shift);
            (mixed >> 7) as usize % n
        };
        let area = self.rect([x, y, w, h]);
        let tile = |i: usize, tint: C| {
            let (u, v) = ((i % 8) as f32 / 8., (i / 8) as f32 / 6.);
            // Stay half a pixel inside the tile, its neighbour must not shine through.
            let uv = Rect::from_min_max(
                pos2(u + 0.0004, v + 0.0005),
                pos2(u + 0.125 - 0.0004, v + 1. / 6. - 0.0005),
            );
            self.p
                .add(egui::epaint::RectShape::filled(area, 0, tint).with_texture(self.faces, uv));
        };
        // Darker complexions are more frequent in the south and among newcomers.
        let warm = [0, 1, 2, 2, 1, 2][nation.min(5)];
        let skin = match bits(3, 20) {
            0..=8 => warm,
            9..=13 => (warm + 1) % 3,
            14 | 15 => 3,
            16 | 17 => 4,
            18 => 5,
            _ => 0,
        };
        let tone = if skin >= 3 {
            bits(9, 2)
        } else if warm == 2 {
            [0, 1, 1, 2, 3][bits(9, 5)]
        } else {
            bits(9, 6)
        };
        let years = f32::from(age);
        let start = 33. + bits(13, 16) as f32;
        let hair = blend(TONES[tone], GREY, ((years - start) / 14.).clamp(0., 0.95));
        let style = match bits(17, 9) {
            // Some lose their hair early and some never.
            0 if years > 43. => 5,
            0 if years > 29. => 4,
            1 if years > 48. => 5,
            _ => [0, 1, 2, 3, 0, 1, 6, 7, 8, 9, 10, 11, 1, 10][bits(17, 14)],
        };
        let jaw = bits(21, 3);
        let (coach, cloth) = match outfit {
            Outfit::Player(c) => (false, c),
            Outfit::Coach(c) => (true, c),
        };
        tile(SHIRT + if coach { 3 } else { bits(5, 3) }, cloth);
        let [r, g, b] = SKIN[skin];
        let skin = C::from_rgb(r, g, b);
        tile(HEAD + jaw, skin);
        if years > 29. {
            let depth = ((years - 28.) * 7.).min(110.) as u8;
            tile(FOLD + usize::from(years > 40.), C::from_black_alpha(depth));
        }
        tile(EYES + bits(11, 3), C::WHITE);
        tile(MOUTH + bits(15, 3), skin);
        // Beards come and go every few years.
        let beard = (bits(23, 97) + usize::from(age) / 4 * 5) % 11;
        if age > 19 && beard < 4 {
            let tint = if beard == 0 {
                hair.gamma_multiply(0.42)
            } else {
                hair
            };
            tile(BEARD + jaw * 4 + beard, tint);
        }
        tile(BROW + bits(19, 3), hair);
        tile(HAIR + style, hair);
        if bits(27, 100) < if coach { 26 } else { 3 } {
            tile(GLASSES, C::WHITE);
        }
    }
}
