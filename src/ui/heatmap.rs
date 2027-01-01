use super::*;
use crate::analysis::{Grid, Spell};
fn filters(c: &Canvas, a: &mut AppState, x: f32) {
    let sc = &mut a.screen;

    if let Some(i) = c.group(
        [x, 234., 289., 36.],
        &a.g.live.ids.map(|i| c.club(i)),
        sc.heat_side,
    ) {
        sc.heat_side = i;
        sc.player = a.g.live.stats[sc.heat_side].len();
    }
    let n = a.g.live.stats[sc.heat_side].len();
    c.label(x, 300., tr!("heat.player"));
    if c.btn([x, 316., 38., 36.], "‹", false) {
        sc.player = (sc.player + n) % (n + 1)
    }
    if c.btn([x + 251., 316., 38., 36.], "›", false) {
        sc.player = (sc.player + 1) % (n + 1)
    }
    let name = if sc.player >= n {
        tr!("heat.team").to_string()
    } else {
        let p = &a.g.teams[a.g.live.ids[sc.heat_side]].players[sc.player];
        format!("{}  {}", p.shirt, p.name)
    };
    c.txt(x + 144., 334., name, 14., INK, MID, true);
    c.label(x, 382., tr!("heat.period"));
    if let Some(i) = c.group(
        [x, 398., 289., 36.],
        &[
            tr!("heat.all_match"),
            tr!("heat.first_half"),
            tr!("heat.second_half"),
        ],
        sc.half,
    ) {
        sc.half = i;
    }
    c.label(x, 464., tr!("heat.possession"));
    if let Some(i) = c.group(
        [x, 480., 289., 36.],
        &[tr!("heat.all"), tr!("heat.own"), tr!("heat.opponent")],
        sc.phase,
    ) {
        sc.phase = i;
    }
    if sc.layer != 0
        && let Some(i) = c.group(
            [x, 526., 289., 30.],
            &[
                tr!("heat.all"),
                tr!("heat.leading"),
                tr!("heat.level"),
                tr!("heat.trailing"),
            ],
            sc.state,
        )
    {
        sc.state = i;
    }
    transparency(c, a, x, 573.);
    let sc = &mut a.screen;
    if c.btn([x, 614., 289., 30.], tr!("heat.reset"), false) {
        sc.player = a.g.live.stats[sc.heat_side].len();
        sc.half = 0;
        sc.phase = 0;
        sc.layer = 0;
        sc.state = 0;
        sc.heat_side = a.g.side();
    }
}
fn transparency(c: &Canvas, a: &mut AppState, x: f32, y: f32) {
    c.label(x, y, tr!("heat.transparency"));
    c.txt(x + 289., y, percent(a.g.alpha), 13., LIME, RIGHT, true);
    c.fill([x, y + 26., 289., 4.], EDGE, 2.);
    let z = a.g.alpha as f32 * 2.89;
    c.fill([x, y + 26., z, 4.], LIME, 2.);
    c.dot(x + z, y + 28., 7., LIME);
    if c.over([x - 5., y + 15., 299., 26.]) && c.ctx.input(|i| i.pointer.primary_down()) {
        a.g.alpha = ((c.mouse.x / c.k - x) / 2.89).round().clamp(0., 100.) as u8;
        a.dirty = true;
    }
}

const COOL: C = C::from_rgb(73, 172, 255);
const WARM: C = C::from_rgb(255, 132, 73);
fn latest(sc: &Screen, spells: &[Spell]) -> usize {
    let last = spells.len().saturating_sub(1);
    sc.change.unwrap_or(last).min(last)
}

const LAYERS: [&str; 7] = [
    "heat.positions",
    "heat.sprints",
    "heat.losses",
    "heat.pressured",
    "heat.regains",
    "heat.shots",
    "heat.exits",
];
fn layer_selector(c: &Canvas, sc: &mut Screen, x: f32, y: f32) {
    let n = LAYERS.len();
    if c.btn([x, y, 32., 28.], "‹", false) {
        sc.layer = (sc.layer + n - 1) % n;
        sc.heat = true;
    }
    if c.btn([x + 257., y, 32., 28.], "›", false) {
        sc.layer = (sc.layer + 1) % n;
        sc.heat = true;
    }
    c.txt(
        x + 144.,
        y + 14.,
        tr!(LAYERS[sc.layer]),
        14.,
        LIME,
        MID,
        true,
    );
}
pub fn controls(c: &Canvas, a: &mut AppState, x: f32) {
    let sc = &mut a.screen;
    if let Some(i) = c.group(
        [x, 144., 289., 38.],
        &[tr!("heat.positions"), tr!("heat.compare")],
        usize::from(sc.comparison),
    ) {
        sc.comparison = i == 1;
        sc.heat = true;
    }
    if sc.comparison {
        comparison(c, a, x)
    } else {
        layer_selector(c, sc, x, 188.);
        filters(c, a, x);
        let sc = &a.screen;
        if sc.layer > 0 {
            let count = positions(a).iter().sum::<f32>();
            c.txt(
                x + 289.,
                661.,
                tr!("heat.count", n = count),
                12.,
                INK,
                RIGHT,
                true,
            );
        }
        c.dot(x + 9., 661., 5., C::YELLOW);
        c.txt(x + 22., 661., tr!("heat.less"), 13., SUB, LEFT, false);
        c.dot(x + 109., 661., 5., RED);
        c.txt(x + 122., 661., tr!("heat.more"), 13., SUB, LEFT, false);
    }
    if c.btn(
        [x, c.h - 76., 289., 38.],
        if a.screen.heat {
            tr!("heat.hide")
        } else {
            tr!("heat.show")
        },
        false,
    ) {
        a.screen.heat = !a.screen.heat;
    }
}

fn clock(seconds: u32) -> String {
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}
fn describe(c: &Canvas, x: f32, y: f32, s: &Spell, tag: &str, col: C) {
    let t = &s.tactics;
    let runs = t.runs.iter().flatten().count();
    c.txt(x, y, tag, 13., col, LEFT, true);
    c.txt(
        x + 289.,
        y,
        format!("{} – {}", clock(s.start), clock(s.start + s.duration)),
        13.,
        INK,
        RIGHT,
        true,
    );
    c.txt(
        x,
        y + 21.,
        format!(
            "{}   ·   {}   ·   {}",
            SHAPES[t.shape],
            tr!(["tactics.defensive", "tactics.balanced", "tactics.attacking"][t.plan]),
            tr!(["heat.press_low", "heat.press_medium", "heat.press_high"][t.press])
        ),
        14.,
        INK,
        LEFT,
        true,
    );
    c.txt(
        x,
        y + 40.,
        tr!("heat.runs", n = runs),
        12.,
        SUB,
        LEFT,
        false,
    );
}
fn comparison(c: &Canvas, a: &mut AppState, x: f32) {
    let spells = &a.g.live.spells;
    let sc = &mut a.screen;
    let idx = latest(sc, spells);
    let s = a.g.side();
    c.txt(
        x,
        207.,
        format!(
            "{}   ·   {}",
            c.club(a.g.manager),
            if sc.layer == 0 {
                tr!("heat.outfield")
            } else {
                tr!("heat.squad")
            }
        ),
        14.,
        INK,
        LEFT,
        true,
    );
    c.txt(
        x + 289.,
        207.,
        if s == 0 {
            tr!("heat.attack_right")
        } else {
            tr!("heat.attack_left")
        },
        13.,
        SUB,
        RIGHT,
        true,
    );
    layer_selector(c, sc, x, 224.);
    if idx == 0 {
        if let Some(first) = spells.first() {
            describe(c, x, 266., first, tr!("heat.current"), LIME);
            c.txt(
                x,
                325.,
                tr!(
                    "heat.final_third_value",
                    n = percent(dec(100. * first.final_third(s), 1))
                ),
                15.,
                INK,
                LEFT,
                true,
            );
        }
        for (i, line) in [
            tr!("heat.how_1"),
            tr!("heat.how_2"),
            tr!("heat.how_3"),
            tr!("heat.how_4"),
        ]
        .iter()
        .enumerate()
        {
            c.txt(x, 380. + i as f32 * 21., line, 14., SUB, LEFT, false);
        }
        c.txt(
            x,
            510.,
            if sc.layer == 0 {
                tr!("heat.legend_time")
            } else {
                tr!("heat.legend_actions")
            },
            13.,
            INK,
            LEFT,
            false,
        );
    } else {
        if spells.len() > 2 {
            if c.btn([x, 254., 32., 23.], "‹", false) && idx > 1 {
                sc.change = Some(idx - 1)
            }
            if c.btn([x + 257., 254., 32., 23.], "›", false) {
                sc.change = (idx + 1 < spells.len() - 1).then_some(idx + 1);
            }
        }
        c.txt(
            x + 144.,
            265.,
            tr!("heat.change", n = idx, total = spells.len() - 1),
            13.,
            SUB,
            MID,
            true,
        );
        let before = &spells[idx - 1];
        let after = &spells[idx];
        describe(c, x, 291., before, tr!("heat.before"), COOL);
        describe(c, x, 347., after, tr!("heat.after"), WARM);
        if let Some(i) = c.group(
            [x, 403., 289., 36.],
            &[
                tr!("heat.before"),
                tr!("heat.difference"),
                tr!("heat.after"),
            ],
            sc.map_mode,
        ) {
            sc.map_mode = i;
            sc.heat = true;
        }
        if sc.map_mode == 1 {
            for (dx, col, text) in [(0., COOL, tr!("heat.less")), (155., WARM, tr!("heat.more"))] {
                c.dot(x + dx + 7., 459., 5., col);
                c.txt(x + dx + 21., 459., text, 13., INK, LEFT, false);
            }
        } else {
            c.txt(
                x,
                459.,
                if sc.layer == 0 {
                    tr!("heat.legend_time")
                } else {
                    tr!("heat.legend_actions")
                },
                13.,
                SUB,
                LEFT,
                false,
            );
        }
        c.line(x, 478., x + 289., 478., EDGE, 1.);
        for (j, spell) in [before, after].into_iter().enumerate() {
            let right = x + 212. + 77. * j as f32;
            let col = [COOL, WARM][j];
            let seconds = spell.duration as f32;
            c.txt(
                right,
                497.,
                [tr!("heat.before"), tr!("heat.after")][j],
                12.,
                col,
                RIGHT,
                true,
            );
            let events = events_in_period(&a.g.live, spell, s, sc.layer).count();
            let metrics = [
                if sc.layer == 0 {
                    percent(dec(100. * spell.final_third(s), 1))
                } else {
                    format!("{}", events)
                },
                percent(dec(100. * spell.possession as f32 / seconds, 1)),
                dec(spell.xg[0] * 5400. / seconds, 2),
                dec(spell.xg[1] * 5400. / seconds, 2),
            ];
            for (i, val) in metrics.iter().enumerate() {
                let y = 522. + i as f32 * 23.;
                if j == 0 {
                    c.txt(
                        x,
                        y,
                        [
                            if sc.layer == 0 {
                                tr!("heat.final_third")
                            } else {
                                tr!("heat.actions")
                            },
                            tr!("heat.ball"),
                            tr!("heat.xg_for"),
                            tr!("heat.xg_against"),
                        ][i],
                        13.,
                        SUB,
                        LEFT,
                        false,
                    );
                }
                c.txt(right, y, val, 14., INK, RIGHT, true);
            }
        }
        let short = before.duration.min(after.duration) < 300;
        c.txt(
            x,
            617.,
            if short {
                tr!("heat.short")
            } else {
                tr!("heat.shares")
            },
            12.,
            if short { ORANGE } else { SUB },
            LEFT,
            true,
        );
    }
    transparency(c, a, x, 647.);
}

fn positions(a: &AppState) -> Grid {
    let sc = &a.screen;
    let mut grid = [0.; 150];
    let n = a.g.live.stats[sc.heat_side].len();
    if sc.layer != 0 {
        for e in &a.g.live.actions {
            if e.side == sc.heat_side
                && e.kind as usize + 1 == sc.layer
                && (sc.player >= n || e.player == sc.player)
                && (sc.half == 0 || sc.half == 1 + usize::from(e.time > 2700))
                && (sc.phase == 0 || sc.phase == 1 + usize::from(!e.own))
                && (sc.state == 0 || e.score_state == 2 - sc.state as i32)
            {
                grid[e.cell] += 1.;
            }
        }
        return grid;
    }
    for (p, st) in a.g.live.stats[sc.heat_side].iter().enumerate() {
        if sc.player < n && p != sc.player {
            continue;
        }
        for (layer, cells) in st.heat.as_chunks::<150>().0.iter().enumerate() {
            if (sc.phase == 0 || sc.phase == 1 + layer % 2)
                && (sc.half == 0 || sc.half == 1 + layer / 2)
            {
                for (value, &count) in grid.iter_mut().zip(cells) {
                    *value += count as f32;
                }
            }
        }
    }
    grid
}
fn events_in_period<'a>(
    m: &'a Match,
    spell: &'a Spell,
    side: usize,
    layer: usize,
) -> impl Iterator<Item = &'a crate::analysis::Action> {
    m.actions.iter().filter(move |e| {
        e.side == side
            && e.kind as usize + 1 == layer
            && e.time > spell.start
            && e.time <= spell.start + spell.duration
    })
}
fn period_map(m: &Match, spell: &Spell, side: usize, layer: usize) -> Grid {
    if layer == 0 {
        return spell.distribution();
    }
    let mut grid = [0.; 150];
    for e in events_in_period(m, spell, side, layer) {
        grid[e.cell] += 5400. / spell.duration.max(1) as f32;
    }
    grid
}
fn map(a: &AppState) -> (Grid, bool, f32) {
    let sc = &a.screen;
    let spells = &a.g.live.spells;
    let peak = |grid: &Grid| grid.iter().fold(0.0_f32, |p, v| p.max(v.abs()));
    if !sc.comparison {
        let grid = positions(a);
        return (grid, false, peak(&grid));
    }
    let i = latest(sc, spells);
    let Some(current) = spells.get(i) else {
        return ([0.; 150], false, 0.);
    };
    let now = period_map(&a.g.live, current, a.g.side(), sc.layer);
    if i == 0 {
        return (now, false, peak(&now));
    }
    let old = period_map(&a.g.live, &spells[i - 1], a.g.side(), sc.layer);
    if sc.map_mode == 1 {
        let grid = if sc.layer == 0 {
            current.change_from(&spells[i - 1])
        } else {
            std::array::from_fn(|i| now[i] - old[i])
        };
        (grid, true, peak(&grid))
    } else {
        (
            if sc.map_mode == 0 { old } else { now },
            false,
            peak(&old).max(peak(&now)),
        )
    }
}

// Interpolate the signed values before choosing colours, so opposing changes
// cancel at their boundary instead of overlapping red and blue paint.
fn sample(grid: &Grid, x: f32, y: f32) -> f32 {
    let x = x.clamp(0., 14.);
    let y = y.clamp(0., 9.);
    let col = x as usize;
    let row = y as usize;
    let horizontal = |r: usize| {
        let start = r * 15 + col;
        let next = r * 15 + (col + 1).min(14);
        grid[start] + (grid[next] - grid[start]) * x.fract()
    };
    let top = horizontal(row);
    top + (horizontal((row + 1).min(9)) - top) * y.fract()
}
pub fn paint(c: &Canvas, a: &AppState, point: impl Fn(Point) -> (f32, f32)) {
    let (grid, diff, peak) = map(a);
    if peak == 0. {
        if a.screen.panel == 3 {
            let (x, y) = point([52.5, 0.]);
            c.fill([x - 137., y - 23., 274., 27.], BG, 6.);
            c.txt(
                x,
                y - 10.,
                if diff {
                    tr!("heat.no_change")
                } else {
                    tr!("heat.no_data")
                },
                13.,
                INK,
                MID,
                true,
            );
        }
        return;
    }
    let mut mesh = Mesh::default();
    let alpha = 1. - a.g.alpha as f32 / 100.;
    for row in 0..=40 {
        for col in 0..=60 {
            let u = col as f32 / 4.;
            let v = row as f32 / 4.;
            let value = sample(&grid, u - 0.5, v - 0.5) / peak;
            let strength = value.abs().sqrt();
            let rgb = if diff {
                if value > 0. {
                    [255, 80, 8]
                } else {
                    [24, 100, 255]
                }
            } else {
                [255, (248. * (1. - strength.powi(2))) as u8, 4]
            };
            let opacity = alpha * strength;
            let color = C::from_rgba_unmultiplied(rgb[0], rgb[1], rgb[2], (255. * opacity) as u8);
            let (x, y) = point([u * 7., v * 6.8]);
            mesh.colored_vertex(c.pos(x, y), color);
            if col > 0 && row > 0 {
                let b = row * 61 + col;
                mesh.add_triangle(b - 62, b - 61, b);
                mesh.add_triangle(b - 62, b, b - 1);
            }
        }
    }
    c.p.add(Shape::mesh(mesh));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filter_by_player_half_and_possession() {
        let mut a = AppState::new(std::env::temp_dir().join("platzelf-heat-filter-test.json"));
        a.g = Game::new();
        a.screen = Screen::new(&a.g);
        a.g.live.until(5400, &a.g.teams, Some(0));
        a.screen.player = a.g.live.line[0][0];
        let full = positions(&a);
        let mut parts = [0.; 150];
        for half in 1..=2 {
            for phase in 1..=2 {
                a.screen.half = half;
                a.screen.phase = phase;
                for (p, value) in parts.iter_mut().zip(positions(&a)) {
                    *p += value;
                }
            }
        }
        assert_eq!(parts, full);
        assert_eq!(full.iter().sum::<f32>(), 5400.);
    }

    #[test]
    fn event_views_reconcile_across_score_and_tactic_changes() {
        let mut a = AppState::new(std::env::temp_dir().join("platzelf-event-filter.json"));
        a.g = Game::new();
        a.screen = Screen::new(&a.g);
        a.g.live.until(1800, &a.g.teams, Some(0));
        a.g.teams[0].press = 2;
        a.g.live.until(5400, &a.g.teams, Some(0));
        for layer in 1..LAYERS.len() {
            a.screen.layer = layer;
            a.screen.state = 0;
            let full = positions(&a);
            let mut pieces = [0.; 150];
            for i in 1..4 {
                a.screen.state = i;
                for (p, value) in pieces.iter_mut().zip(positions(&a)) {
                    *p += value;
                }
            }
            assert_eq!(pieces, full);
            let mut raw = [0.; 150];
            for spell in &a.g.live.spells {
                let grid = period_map(&a.g.live, spell, 0, layer);
                for (p, v) in raw.iter_mut().zip(grid) {
                    *p += v * spell.duration as f32 / 5400.;
                }
            }
            assert_eq!(raw, full);
        }
    }
}
