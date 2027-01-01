//! The few coaches who cross the manager's path again and again.
use super::*;

pub fn show(c: &Canvas, a: &AppState) {
    let g = &a.g;
    let mut list: Vec<_> = g.rivals().collect();
    list.sort_by(|a, b| b.heat.total_cmp(&a.heat));
    let w = (c.w - 52.) / 2.;
    let h = (c.h - 173.) / 2.;
    for (i, r) in list.into_iter().take(4).enumerate() {
        let x = 20. + (i % 2) as f32 * (w + 12.);
        let y = 141. + (i / 2) as f32 * (h + 12.);
        c.fill([x, y, w, h], CARD, 12.);
        let face = [x + 18., y + 18., 118., 118.];
        c.fill(face, BAR, 10.);
        super::week::bench_face(c, r, face);
        let tx = x + 154.;
        c.txt(tx, y + 34., &r.name, 20., INK, LEFT, true);
        c.txt(
            x + w - 20.,
            y + 34.,
            tr!("market.age", n = r.age),
            13.,
            SUB,
            RIGHT,
            false,
        );
        if let Some(club) = r.club {
            c.crest(tx + 10., y + 64., 11., club);
            c.txt(tx + 30., y + 64., c.club(club), 15., INK, LEFT, true);
            let league = g.division_of(club);
            let place = g
                .table(league)
                .iter()
                .position(|&id| id == club)
                .unwrap_or(0)
                + 1;
            let text = tr!(
                "club.position",
                league = crate::world::division_name(league),
                n = place
            );
            c.txt(tx, y + 88., text, 13., SUB, LEFT, false);
        } else {
            c.txt(tx, y + 64., tr!("rivals.no_club"), 15., SUB, LEFT, false);
        }
        c.txt(tx, y + 116., r.style.name(), 15., BLUE, LEFT, true);
        c.para(
            [x + 20., y + 150., w - 40., 40.],
            r.style.about(),
            14.,
            SUB,
            false,
        );
        c.line(x + 20., y + 196., x + w - 20., y + 196., EDGE, 1.);
        c.label(x + 20., y + 217., tr!("rivals.duels"));
        let [won, drawn, lost] = r.duels;
        c.txt(
            x + 20.,
            y + 241.,
            format!("{won} / {drawn} / {lost}"),
            18.,
            INK,
            LEFT,
            true,
        );
        c.label(x + 200., y + 217., tr!("rivals.heat"));
        c.fill([x + 200., y + 236., w - 220., 10.], BG, 5.);
        c.fill(
            [
                x + 200.,
                y + 236.,
                ((w - 220.) * r.heat / 100.).max(10.),
                10.,
            ],
            if r.heat > 60. { RED } else { ORANGE },
            5.,
        );
        c.para(
            [x + 20., y + 258., w - 40., 36.],
            r.memory(),
            13.,
            INK,
            false,
        );
    }
}
