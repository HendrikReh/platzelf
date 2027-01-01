//! The page for a new career: club, difficulty and world code.
use super::*;
use crate::legacy::CHALLENGES;
use crate::world::{self, Difficulty, SIZES, Start, TIERS};

#[derive(Clone)]
pub struct Draft {
    seed: u32,
    divisions: Vec<Vec<usize>>,
    division: usize,
    club: usize,
    level: Difficulty,
    challenge: usize,
    /// What has been typed so far.
    code: String,
    typing: bool,
}
impl Draft {
    pub fn new() -> Self {
        Self::of(world::random_seed())
    }
    fn of(seed: u32) -> Self {
        Self {
            seed,
            divisions: world::pyramid(seed).1,
            division: 0,
            club: 0,
            level: Difficulty::Normal,
            challenge: 0,
            code: world::code(seed),
            typing: false,
        }
    }
    #[cfg(test)]
    pub fn pick(&mut self, challenge: usize) {
        self.challenge = challenge;
    }
    #[cfg(test)]
    pub fn show(&mut self, division: usize) {
        self.division = division;
        self.club = self.divisions[division][0];
    }
    pub fn stop(&mut self) {
        self.typing = false;
    }
    fn change(&mut self, seed: u32) {
        let (level, club, challenge) = (self.level, self.club, self.challenge);
        *self = Self::of(seed);
        self.level = level;
        self.challenge = challenge;
        self.club = club;
        self.division = self
            .divisions
            .iter()
            .position(|d| d.contains(&club))
            .unwrap_or(0);
    }
}
pub fn show(c: &Canvas, a: &mut AppState, [x, y, w, h]: Box2) {
    type_code(c, &mut a.screen.draft);
    let d = &mut a.screen.draft;
    let left = 490.;
    let names: Vec<_> = (0..SIZES.len()).map(world::division_name).collect();
    c.label(x, y + 8., tr!("start.league"));
    for (i, name) in names.iter().enumerate() {
        let gap = if i >= TIERS { 26. } else { 0. };
        let b = [x, y + 22. + i as f32 * 32. + gap, 188., 29.];
        if i == TIERS {
            c.label(x, b[1] - 10., tr!("start.abroad"));
        }
        let on = d.division == i;
        if on || c.over(b) {
            c.fill(b, if on { EDGE } else { BAR }, 6.);
        }
        let color = if on { LIME } else { INK };
        c.txt(x + 12., b[1] + 14.5, name, 14., color, LEFT, on);
        if c.hit(b) {
            d.division = i;
        }
    }
    let lx = x + 204.;
    c.label(lx, y + 8., tr!("start.club"));
    let mut ids = d.divisions[d.division].clone();
    ids.sort_by_key(|&id| (id != 0, c.club(id)));
    let step = (h - 24.) / 18.;
    for (i, id) in ids.iter().enumerate() {
        let bx = lx;
        let b = [bx, y + 22. + i as f32 * step, 262., step - 2.];
        let on = d.club == *id;
        if on || c.over(b) {
            c.fill(b, if on { EDGE } else { BAR }, 6.);
        }
        let mid = b[1] + b[3] / 2.;
        c.crest(bx + 17., mid, 9.5, *id);
        c.txt(
            bx + 36.,
            mid,
            c.club(*id),
            14.,
            if on { LIME } else { INK },
            LEFT,
            on,
        );
        if *id == 0 {
            c.txt(
                bx + b[2] - 10.,
                mid,
                tr!("start.suggested"),
                12.,
                LIME,
                RIGHT,
                false,
            );
        }
        if c.hit(b) {
            d.club = *id;
        }
    }
    let rx = x + left;
    let rw = x + w - rx;
    c.crest(rx + 40., y + 52., 36., d.club);
    c.txt(rx + 94., y + 38., c.club(d.club), 23., INK, LEFT, true);
    let home = d
        .divisions
        .iter()
        .position(|v| v.contains(&d.club))
        .unwrap_or(0);
    c.txt(
        rx + 94.,
        y + 66.,
        world::division_name(home),
        15.,
        SUB,
        LEFT,
        false,
    );
    c.para(
        [rx, y + 104., rw, 60.],
        tr!([
            "start.about_low",
            "start.about_low",
            "start.about_mid",
            "start.about_mid",
            "start.about_pro",
            "start.about_top"
        ][home.min(5)]),
        14.,
        SUB,
        false,
    );
    c.label(rx, y + 168., tr!("start.level"));
    let levels = [
        Difficulty::Relaxed,
        Difficulty::Normal,
        Difficulty::Demanding,
    ];
    if let Some(i) = c.group(
        [rx, y + 182., rw, 38.],
        &all(["level.relaxed", "level.normal", "level.demanding"]),
        d.level as usize,
    ) {
        d.level = levels[i];
    }
    c.para(
        [rx, y + 228., rw, 44.],
        tr!([
            "level.relaxed_about",
            "level.normal_about",
            "level.demanding_about"
        ][d.level as usize]),
        14.,
        SUB,
        false,
    );
    c.label(rx, y + 290., tr!("start.challenge"));
    let open = |i: usize| CHALLENGES[i].fits(home);
    while !open(d.challenge) {
        d.challenge = (d.challenge + 1) % CHALLENGES.len();
    }
    let n = CHALLENGES.len();
    if c.btn([rx, y + 304., 38., 38.], "‹", false) {
        d.challenge = (1..=n)
            .map(|k| (d.challenge + n - k) % n)
            .find(|&i| open(i))
            .unwrap_or(0);
    }
    if c.btn([rx + rw - 38., y + 304., 38., 38.], "›", false) {
        d.challenge = (1..=n)
            .map(|k| (d.challenge + k) % n)
            .find(|&i| open(i))
            .unwrap_or(0);
    }
    c.fill([rx + 44., y + 304., rw - 88., 38.], BAR, 7.);
    let challenge = CHALLENGES[d.challenge];
    let color = if d.challenge == 0 { SUB } else { LIME };
    c.txt(
        rx + rw / 2.,
        y + 323.,
        challenge.name(),
        15.,
        color,
        MID,
        true,
    );
    c.para([rx, y + 350., rw, 44.], challenge.about(), 14., SUB, false);
    c.label(rx, y + 412., tr!("start.code"));
    let field = [rx, y + 426., 190., 42.];
    if c.click {
        d.typing = c.over(field);
        if d.typing {
            d.code.clear();
        } else if d.code.is_empty() {
            d.code = world::code(d.seed);
        }
    }
    c.fill(field, BG, 7.);
    if d.typing {
        c.fill([rx, y + 466., 190., 2.], LIME, 1.);
    }
    let shown = if d.typing {
        format!("{}|", d.code)
    } else {
        d.code.clone()
    };
    c.txt(rx + 16., y + 447., shown, 19., LIME, LEFT, true);
    if c.btn(
        [rx + 202., y + 426., rw - 202., 42.],
        tr!("start.new_world"),
        false,
    ) {
        d.change(world::random_seed());
    }
    c.para(
        [rx, y + 476., rw, 44.],
        tr!("start.code_hint"),
        13.,
        SUB,
        false,
    );
    let start = Start {
        seed: d.seed,
        club: d.club,
        level: d.level,
        challenge,
    };
    if c.btn([rx, y + h - 54., rw, 54.], tr!("start.go"), true) {
        a.begin(start);
    }
}
/// Letters and digits from the keyboard or the clipboard.
fn type_code(c: &Canvas, d: &mut Draft) {
    if !d.typing {
        return;
    }
    let (text, back) = c.ctx.input(|i| {
        let mut text = String::new();
        for event in &i.events {
            if let egui::Event::Text(t) | egui::Event::Paste(t) = event {
                text += t;
            }
        }
        (text, i.key_pressed(Key::Backspace))
    });
    if back {
        d.code.pop();
    }
    for ch in text.chars().filter(|c| c.is_ascii_alphanumeric()) {
        if d.code.chars().count() < 8 {
            d.code.push(ch.to_ascii_uppercase());
            if d.code.len() == 4 {
                d.code.push('-');
            }
        }
    }
    if let Some(seed) = world::decode(&d.code) {
        d.change(seed);
    }
}
