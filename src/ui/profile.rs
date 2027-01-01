use super::*;
use crate::{restarts::EVENTS, training::Drill};

const KEYS: [&str; 32] = [
    "attr.dribbling",
    "attr.tackling",
    "attr.passing",
    "attr.left_foot",
    "attr.right_foot",
    "attr.fitness",
    "attr.sprint",
    "attr.endurance",
    "attr.height",
    "attr.weight",
    "attr.heading",
    "attr.free_kick",
    "attr.penalty",
    "attr.corner",
    "attr.throw_in",
    "attr.touch",
    "attr.finishing",
    "attr.crossing",
    "attr.decision",
    "attr.awareness",
    "attr.acceleration",
    "attr.agility",
    "attr.repeat",
    "attr.strength",
    "attr.jump",
    "attr.anticipation",
    "attr.positioning",
    "attr.composure",
    "attr.reflex",
    "attr.handling",
    "attr.command",
    "attr.distribution",
];

fn values(p: &Player, fit: f32) -> [f32; 32] {
    let s = &p.profile;
    [
        s.dribbling,
        s.tackling,
        s.passing,
        s.left_foot,
        s.right_foot,
        fit,
        s.sprint,
        s.endurance,
        s.height as f32,
        s.weight as f32,
        s.heading,
        s.free_kick,
        s.penalty,
        s.corner,
        s.throw_in,
        s.touch,
        s.finishing,
        s.crossing,
        s.decision,
        s.awareness,
        s.acceleration,
        s.agility,
        s.repeat,
        s.strength,
        s.jump,
        s.anticipation,
        s.positioning,
        s.composure,
        s.reflex,
        s.handling,
        s.command,
        s.distribution,
    ]
}
fn unit(key: usize, value: f32) -> String {
    let n = value.round();
    match key {
        5 => percent(n),
        8 => tr!("unit.cm", n = n),
        9 => tr!("unit.kg", n = n),
        _ => n.to_string(),
    }
}
fn drill(key: usize) -> Option<Drill> {
    use Drill::*;
    match key {
        0 | 15 | 19 => Some(Technique),
        3 | 4 => Some(WeakFoot),
        1 | 25 | 26 => Some(Defence),
        2 | 18 | 21 => Some(Passing),
        5 => Some(Recovery),
        6 | 20 | 22 => Some(Sprint),
        7 => Some(Endurance),
        10 | 16 | 27 => Some(Finishing),
        11..=14 => Some(SetPieces),
        17 => Some(Transition),
        23 | 24 => Some(Strength),
        28..=31 => Some(Keeper),
        _ => None,
    }
}
pub fn show(c: &Canvas, sc: &mut Screen, g: &Game) {
    let s = sc.roster;
    let m = &g.live;
    let t = &g.teams[m.ids[s]];
    let color = KIT[s];
    if let Some(i) = c.group(
        [375., 83., 353., 42.],
        &all([
            "profile.basic",
            "profile.performance",
            "profile.load",
            "profile.person",
        ]),
        sc.detail,
    ) {
        sc.detail = i;
        if i < 2 {
            sc.attribute = i * 15;
        }
    }
    let rank = sc.attribute;
    let field: Vec<_> = t
        .players
        .iter()
        .zip(&m.stats[s])
        .map(|(p, st)| values(p, st.fit))
        .collect();
    let mut list: Vec<_> = (0..field.len()).collect();
    list.sort_by(|&a, &b| field[b][rank].total_cmp(&field[a][rank]));
    let mut picked = sc
        .selected
        .filter(|(side, _)| *side == s)
        .map_or(list[0], |(_, p)| p);
    c.fill([20., 141., 318., c.h - 161.], CARD, 12.);
    c.label(39., 166., tr!("profile.squad"));
    c.txt(
        319.,
        166.,
        format!("{}  ↓", tr!(KEYS[rank])),
        14.,
        color,
        RIGHT,
        true,
    );
    let step = (c.h - 215.) / field.len() as f32;
    for (j, &i) in list.iter().enumerate() {
        let y = 183. + (j as f32 + 0.5) * step;
        let b = [28., y - step / 2., 302., step - 1.];
        let hot = c.over(b);
        if hot && c.click {
            picked = i;
        }
        if picked == i || hot {
            c.fill(b, if picked == i { EDGE } else { BAR }, 6.);
        }
        let pl = &t.players[i];
        c.txt(
            48.,
            y,
            pl.shirt,
            13.,
            if m.line[s].contains(&i) { color } else { SUB },
            MID,
            true,
        );
        c.txt(71., y, pl.short_name(), 14., INK, LEFT, picked == i);
        c.txt(218., y, pl.role.short(), 12., SUB, LEFT, true);
        c.txt(
            318.,
            y,
            unit(rank, field[i][rank]),
            14.,
            if picked == i { color } else { INK },
            RIGHT,
            true,
        );
    }
    sc.selected = Some((s, picked));
    let player = &t.players[picked];
    let stat = &m.stats[s][picked];
    let x = 356.;
    let w = c.w - x - 20.;
    c.fill([x, 141., w, 106.], CARD, 12.);
    c.fill([x + 10., 151., 86., 86.], BAR, 9.);
    let shirt = crest::colors(m.ids[s])[0];
    c.face(
        [x + 10., 151., 86., 86.],
        player.face,
        player.nation,
        player.age,
        Outfit::Player(shirt),
    );
    c.txt(
        x + 112.,
        178.,
        format!("#{}  {}", player.shirt, player.full_name()),
        24.,
        INK,
        LEFT,
        true,
    );
    let status = if stat.sent {
        tr!("profile.sent_off").into()
    } else if let Some(slot) = m.line[s].iter().position(|&i| i == picked) {
        tr!(
            "profile.rating",
            role = ROLES[t.shape][slot].short(),
            n = player.rating_at(t.shape, slot, stat.fit).round()
        )
    } else if stat.seconds > 0 {
        tr!("profile.replaced").into()
    } else if let Some(injury) = player.injury {
        tr!("week.injured", what = injury.name(), n = injury.weeks)
    } else if player.ban > 0 {
        tr!("profile.banned").into()
    } else {
        tr!("profile.bench").into()
    };
    c.txt(
        x + 112.,
        210.,
        format!("{}    /    {}", c.club(m.ids[s]), status),
        14.,
        SUB,
        LEFT,
        false,
    );
    for (i, (key, val)) in [
        (
            tr!("profile.height"),
            tr!("unit.cm", n = player.profile.height),
        ),
        (
            tr!("profile.weight"),
            tr!("unit.kg", n = player.profile.weight),
        ),
        (
            tr!("profile.foot"),
            if player.left {
                tr!("profile.left")
            } else {
                tr!("profile.right")
            }
            .into(),
        ),
    ]
    .iter()
    .enumerate()
    {
        let left = x + w - 273. + 91. * i as f32;
        c.label(left, 179., key);
        c.txt(left, 207., val, 18., INK, LEFT, true);
    }
    if sc.detail == 3 {
        person(c, g, m.ids[s], player, [x, 263., w, c.h - 283.]);
        return;
    }
    c.fill([x, 263., w, 339.], CARD, 12.);
    let width = (w - 32.) / 3.;
    if sc.detail == 2 {
        let mv = &stat.motion;
        let dev = &player.dev;
        let meters = |m: f32| tr!("unit.metres", n = m.round());
        let sprint = |m: f32| {
            tr!(
                "unit.seconds",
                n = dec(player.profile.sprint_time(m, stat.fit), 2)
            )
        };
        for (i, (key, val)) in [
            (
                tr!("profile.played"),
                tr!(
                    "profile.played_value",
                    n = stat.seconds / 60,
                    m = meters(mv.fast_m)
                ),
            ),
            (tr!("profile.distance"), meters(stat.meters)),
            (
                tr!("profile.top_speed"),
                tr!("unit.kmh", n = dec(mv.peak * 3.6, 1)),
            ),
            (
                tr!("profile.sprints"),
                format!("{} · {}", mv.sprints, meters(mv.sprint_m)),
            ),
            (
                tr!("profile.bursts"),
                format!("{} / {}", mv.starts, mv.stops),
            ),
            (
                tr!("profile.fitness"),
                format!("{:.0} → {}", stat.start, percent(stat.fit.round())),
            ),
            (tr!("profile.residual"), dec(dev.residual, 1)),
            (tr!("profile.sprint20"), sprint(20.)),
            (
                tr!("profile.ift"),
                tr!("unit.kmh", n = dec(player.profile.intermittent_speed(), 1)),
            ),
            (tr!("profile.sharpness"), percent(dev.sharpness.round())),
            (tr!("profile.runs"), percent(dev.familiarity.round())),
            (
                tr!("profile.last_training"),
                tr!("profile.attended", n = dev.attended),
            ),
            (
                tr!("profile.training_distance"),
                dev.block.map_or_else(|| "–".into(), |b| meters(b.meters)),
            ),
            (
                if t.pro {
                    tr!("profile.fast_pro")
                } else {
                    tr!("profile.fast")
                },
                dev.block.map_or_else(|| "–".into(), |b| meters(b.fast)),
            ),
            (
                tr!("profile.effort"),
                dev.block
                    .map_or_else(|| "–".into(), |b| tr!("unit.load", n = b.srpe.round())),
            ),
            if t.pro {
                (
                    tr!("profile.sprint_block"),
                    dev.block
                        .filter(|b| b.peak_set > 0.)
                        .map_or_else(|| "–".into(), |b| meters(b.peak_set)),
                )
            } else {
                (tr!("profile.sprint30"), sprint(30.))
            },
            (
                tr!("profile.command"),
                format!("{:.0}", player.profile.command),
            ),
            (
                tr!("profile.distribution"),
                format!("{:.0}", player.profile.distribution),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let l = x + 22. + (i / 9) as f32 * w * 0.5;
            let y = 286. + (i % 9) as f32 * 36.;
            c.txt(l, y, key, 14., SUB, LEFT, false);
            c.txt(l + w * 0.5 - 46., y, val, 16., color, RIGHT, true);
            c.line(l, y + 16., l + w * 0.5 - 46., y + 16., EDGE, 1.);
        }
    } else {
        let labels = if sc.detail == 0 {
            [
                tr!("profile.head_technique"),
                tr!("profile.head_body"),
                tr!("profile.head_set"),
            ]
        } else {
            [
                tr!("profile.head_ball"),
                tr!("profile.head_athletic"),
                tr!("profile.head_reading"),
            ]
        };
        for (j, title) in labels.iter().enumerate() {
            let left = x + 16. + j as f32 * width;
            c.label(left + 10., 290., title);
            for row in 0..5 {
                let i = sc.detail * 15 + j * 5 + row;
                let y = 319. + row as f32 * 46.;
                let b = [left, y - 9., width - 6., 43.];
                let hot = c.over(b);
                if hot && c.click {
                    sc.attribute = i;
                }
                if i == rank || hot {
                    c.fill(b, if i == rank { EDGE } else { BAR }, 6.);
                }
                let v = field[picked][i];
                let avg = field.iter().map(|p| p[i]).sum::<f32>() / field.len() as f32;
                c.txt(left + 10., y + 4., tr!(KEYS[i]), 14., INK, LEFT, false);
                c.txt(
                    left + width - 17.,
                    y + 4.,
                    unit(i, v),
                    14.,
                    color,
                    RIGHT,
                    true,
                );
                let bw = width - 27.;
                let scale = match i {
                    8 => 210.,
                    9 => 110.,
                    _ => 100.,
                };
                c.fill([left + 10., y + 20., bw, 5.], BG, 2.);
                c.fill(
                    [left + 10., y + 20., bw * v / scale, 5.],
                    if i == 5 && v < 65. { ORANGE } else { color },
                    2.,
                );
                let mx = left + 10. + bw * avg / scale;
                c.line(mx, y + 18., mx, y + 27., INK, 1.7);
            }
        }
        c.line(x + 28., 551., x + 28., 564., INK, 2.);
        c.txt(x + 39., 558., tr!("profile.average"), 13., SUB, LEFT, false);
        let tip = drill(rank).map_or(tr!("profile.fixed").into(), |d| {
            tr!(
                "profile.tip",
                what = tr!(KEYS[rank]),
                drill = d.name(),
                exercise = d.exercise()
            )
        });
        c.txt(x + 26., 582., tip, 13., color, LEFT, true);
    }
    let by = 618.;
    c.fill([x, by, w, c.h - by - 20.], CARD, 12.);
    c.txt(
        x + 22.,
        by + 26.,
        tr!("profile.specialists"),
        17.,
        INK,
        LEFT,
        true,
    );
    c.txt(
        x + w - 22.,
        by + 26.,
        tr!("profile.specialists_hint"),
        13.,
        SUB,
        RIGHT,
        false,
    );
    for (i, &kind) in EVENTS[..4].iter().enumerate() {
        let slot = m.specialist(&g.teams, s, kind, None);
        let id = m.line[s][slot];
        let left = x + 22. + (w - 24.) / 4. * i as f32;
        let p = &t.players[id];
        c.txt(left, by + 64., kind.label(), 13., SUB, LEFT, false);
        c.txt(
            left,
            by + 90.,
            format!("#{}  {}", p.shirt, p.name),
            16.,
            if id == picked { color } else { INK },
            LEFT,
            true,
        );
        c.txt(
            left,
            by + 112.,
            tr!("profile.value", n = kind.rating(&p.profile).round()),
            13.,
            SUB,
            LEFT,
            false,
        );
    }
}

/// Age, character, outlook, contract and the career so far.
fn person(c: &Canvas, g: &Game, club: usize, p: &Player, [x, y, w, h]: Box2) {
    let left = w * 0.47;
    c.fill([x, y, left, h], CARD, 12.);
    let lx = x + 22.;
    let rows = [
        (tr!("profile.age"), p.age.to_string()),
        (
            tr!("profile.nation"),
            tr!(crate::europe::COUNTRIES[p.nation]).to_string(),
        ),
        (tr!("market.col_outlook"), p.outlook()),
        (
            tr!("market.col_morale"),
            super::week::mood(p.morale).to_string(),
        ),
        (
            tr!("market.wage"),
            tr!("unit.per_week", sum = money(p.wage.into())),
        ),
        (tr!("market.years"), p.until.to_string()),
        (
            tr!("profile.since"),
            if p.homegrown && p.seasons.iter().all(|s| s.club == club) {
                tr!("profile.homegrown").to_string()
            } else {
                p.seasons
                    .iter()
                    .rev()
                    .take_while(|s| s.club == club)
                    .last()
                    .map_or(g.year, |s| s.year)
                    .to_string()
            },
        ),
    ];
    for (i, (key, value)) in rows.into_iter().enumerate() {
        let row = y + 30. + i as f32 * 33.;
        c.txt(lx, row, key, 14., SUB, LEFT, false);
        c.txt(x + left - 22., row, value, 15., INK, RIGHT, true);
        c.line(lx, row + 16., x + left - 22., row + 16., EDGE, 1.);
    }
    let mut top = y + 30. + 7. * 33. + 12.;
    c.label(lx, top, tr!("profile.character"));
    top += 20.;
    for t in &p.traits {
        c.txt(lx, top + 8., t.name(), 16., LIME, LEFT, true);
        top += 20.;
        top += c.para([lx, top, left - 44., 40.], t.effect(), 14., SUB, false) + 12.;
    }
    let rx = x + left + 12.;
    let rw = w - left - 12.;
    c.fill([rx, y, rw, h], CARD, 12.);
    c.txt(
        rx + 22.,
        y + 28.,
        tr!("profile.career"),
        17.,
        INK,
        LEFT,
        true,
    );
    let cols = [
        rx + 22.,
        rx + 92.,
        rx + rw - 136.,
        rx + rw - 88.,
        rx + rw - 22.,
    ];
    for (i, label) in [
        tr!("history.season"),
        tr!("league.club"),
        tr!("league.played"),
        tr!("league.goals"),
        tr!("profile.grade"),
    ]
    .into_iter()
    .enumerate()
    {
        let align = if i < 2 { LEFT } else { RIGHT };
        c.txt(cols[i], y + 60., label, 12., SUB, align, true);
    }
    let now = (g.year, club, p.games, p.goals, p.overall());
    let past = p
        .seasons
        .iter()
        .rev()
        .map(|s| (s.year, s.club, s.games, s.goals, s.rating));
    let rows = ((h - 84.) / 27.) as usize;
    for (i, (year, id, games, goals, rating)) in
        std::iter::once(now).chain(past).take(rows).enumerate()
    {
        let row = y + 88. + i as f32 * 27.;
        if i % 2 == 0 {
            c.fill([rx + 10., row - 13., rw - 20., 26.], BAR, 4.);
        }
        c.txt(cols[0], row, season(year), 13., SUB, LEFT, false);
        c.txt(cols[1], row, c.club(id), 13., INK, LEFT, i == 0);
        c.txt(cols[2], row, games, 13., INK, RIGHT, false);
        c.txt(cols[3], row, goals, 13., INK, RIGHT, false);
        c.txt(cols[4], row, rating.round(), 13., LIME, RIGHT, true);
    }
}
