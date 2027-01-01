//! Reproducible cohort checks. Sources and inclusion criteria in docs/calibration.md.
use crate::{
    model::{
        Game, ROLES,
        Role::{self, *},
    },
    pitch::Match,
};
const POS: [Role; 5] = [CentreBack, LeftBack, CentreMid, LeftMid, Striker];
// Best five values per metric and player, rescale 98-minute games to 90.
const REG: [[f32; 3]; 5] = [
    [10178.1, 398.1, 124.6],
    [11197.9, 995.8, 399.1],
    [11962.8, 818.5, 212.9],
    [11395.3, 767.1, 265.4],
    [11679.8, 811., 369.1],
];
const BL: [[f32; 2]; 5] = [
    [10030., 160.],
    [10720., 310.],
    [11550., 210.],
    [11190., 370.],
    [10700., 330.],
];
// Equal weight to the three published outcome strata, not pooled player means.
const CL: [[f32; 3]; 5] = [
    [10196.3, 543., 93.7],
    [10927.7, 824., 190.],
    [11886.7, 822., 90.],
    [11104., 902.3, 170.],
    [10490.3, 762.3, 138.7],
];
#[derive(Default)]
struct Sample {
    n: usize,
    sum: [f32; 6],
}
impl Sample {
    fn mean(&self) -> [f32; 6] {
        self.sum.map(|v| v / self.n as f32)
    }
}
fn run(first: usize, count: usize) {
    let pro = Game::professional(0, 0);
    let mut am = Game::new();
    let [low, regional] = [0, 3].map(|d| am.divisions[d].clone());
    let top = &pro.divisions[5..];
    for &id in &regional {
        am.teams[id].shape = 1;
    }
    for level in 0..4 {
        let g = if level >= 2 { &pro } else { &am };
        let mut rows: [[Sample; 3]; 5] = Default::default();
        let mut dist = vec![];
        let mut best = std::collections::BTreeMap::new();
        for seed in first..first + if level == 1 { 96 } else { count } {
            let mut rng = crate::model::Rng(8345 + seed as u64 * 141);
            let mut pick = |n| rng.next() as usize % n;
            let ids = match level {
                0 => {
                    let i = pick(12);
                    [low[i], low[(i + 1 + pick(11)) % 12]]
                }
                1 => {
                    let i = seed - first;
                    [regional[i % 16], regional[(i % 16 + 1 + i / 16) % 16]]
                }
                2 => {
                    let i = pick(18);
                    [top[0][i], top[0][(i + 1 + pick(17)) % 18]]
                }
                _ => {
                    let i = pick(6);
                    let mut best = |i: usize| {
                        let mut ids = top[i].clone();
                        ids.sort_by(|&a, &b| pro.teams[b].level.total_cmp(&pro.teams[a].level));
                        ids[pick(6)]
                    };
                    let first = best(i);
                    [first, best((i + 1 + seed % 5) % 6)]
                }
            };
            let mut m = Match::new(ids, &g.teams, seed as u64, level != 0);
            m.european = level == 3;
            let elevens = m.line;
            m.until(5400, &g.teams, None);
            if level == 2 && (m.score[0] - m.score[1]).abs() > 1 {
                continue;
            }
            for s in 0..2 {
                let t = &g.teams[ids[s]];
                let result = if level == 3 {
                    (1 + (m.score[s] - m.score[1 - s]).signum()) as usize
                } else {
                    0
                };
                for i in 1..11 {
                    let p = elevens[s][i];
                    let st = &m.stats[s][p];
                    if st.seconds != 5400 {
                        continue;
                    }
                    let role = match ROLES[t.shape][i] {
                        CentreBack => 0,
                        LeftBack | RightBack => 1,
                        CentreMid => 2,
                        Striker => 4,
                        _ => 3,
                    };
                    if level == 1 {
                        let mo = &st.motion;
                        best.entry((role, ids[s], p))
                            .or_insert_with(Vec::new)
                            .push([st.meters, mo.fast_m - mo.sprint_m, mo.sprint_m]);
                        continue;
                    }
                    let row = &mut rows[role][result];
                    row.n += 1;
                    let mo = &st.motion;
                    dist.push(st.meters);
                    for (dst, val) in row.sum.iter_mut().zip([
                        st.meters,
                        mo.above24,
                        mo.fast_m - mo.sprint_m,
                        mo.sprint_m,
                        mo.peak,
                        st.start - st.fit,
                    ]) {
                        *dst += val;
                    }
                }
            }
        }
        if level == 1 {
            let mut err = [0.; 3];
            for ((role, _, _), mut games) in best {
                if games.len() < 5 {
                    continue;
                }
                let row = &mut rows[role][0];
                row.n += 1;
                for j in 0..3 {
                    games.sort_by(|a, b| b[j].total_cmp(&a[j]));
                    row.sum[j] += games[..5].iter().map(|g| g[j]).sum::<f32>() / 5.;
                }
            }
            for (i, row) in rows.iter().enumerate() {
                let means = row[0].mean();
                assert!(row[0].n > 0);
                println!("regional {:?} n={} {:.0?}", POS[i], row[0].n, &means[..3]);
                for j in 0..3 {
                    err[j] += (means[j] * 98. / 90. / REG[i][j] - 1.).abs() * 20.;
                }
            }
            println!("Regional MAPE {err:.1?}");
            assert!(err[0] < 6. && err[1] < 20. && err[2] < 25.);
            continue;
        }
        dist.sort_by(f32::total_cmp);
        let median = (dist[(dist.len() - 1) / 2] + dist[dist.len() / 2]) * 0.5;
        println!(
            "Level {level} n={} med {:.0}    metres  >24   19.8-25.2   sprint    peak   fit",
            dist.len(),
            median
        );
        let mut error = [0.; 3];
        for (i, strata) in rows.iter().enumerate() {
            let k = if level == 3 { 3 } else { 1 };
            let mut means = [0.; 6];
            for v in &strata[..k] {
                assert!(v.n > 0);
                for (j, val) in v.mean().into_iter().enumerate() {
                    means[j] += val / k as f32;
                }
            }
            println!("{:?} {:.1?}", POS[i], means);
            let rel = |v: f32, target: f32| (v / target - 1.).abs() * 20.;
            if level == 2 {
                for j in 0..2 {
                    error[j] += rel(means[j], BL[i][j]);
                }
            } else if level == 3 {
                for (j, v) in [means[0], means[2], means[3]].into_iter().enumerate() {
                    error[j] += rel(v, CL[i][j]);
                }
            }
        }
        match level {
            0 => assert!((median - 8000.).abs() < 800.),
            2 => {
                println!("BL MAPE {:.1?}", &error[..2]);
                assert!(error[0] < 5. && error[1] < 18.);
            }
            3 => {
                println!("CL MAPE {error:.1?}");
                assert!(error[0] < 5. && error[1] < 18. && error[2] < 25.);
            }
            _ => unreachable!(),
        }
    }
}
#[test]
#[ignore = "Run explicitly to reproduce the calibration cohort"]
fn fit_cohort() {
    run(10000, 64);
}

#[test]
fn holdout_fixtures() {
    run(20000, 96);
}

use crate::{
    profile::Profile,
    training::{Development, Drill::*, Week},
    workload::Session,
};
fn athlete(score: f32) -> Profile {
    Profile {
        sprint: score,
        acceleration: score,
        endurance: score,
        ..Default::default()
    }
}
#[test]
fn session_rates_and_peak_windows() {
    let p = athlete(80.);
    let mut session = Session {
        pro: false,
        minutes: 100.,
        intensity: 1.,
        days_to_match: 5,
        space: 0,
        drill: Passing,
    };
    for (space, minutes, total, fast) in [
        (0, 100., 5365.32, 111.24),
        (1, 98., 5204.1, 314.28),
        (2, 94., 6345., 248.16),
    ] {
        session.minutes = minutes;
        session.space = space;
        let loads = POS.map(|r| session.estimate(r, &p));
        let mean = |f: fn(&crate::workload::Load) -> f32| loads.iter().map(f).sum::<f32>() / 5.;
        println!(
            "Amateur {space} {:.2} {:.2}",
            mean(|l| l.meters),
            mean(|l| l.fast)
        );
        assert!((mean(|l| l.meters) - total).abs() < 0.1);
        assert!((mean(|l| l.fast) - fast).abs() < 0.1);
    }
    session.pro = true;
    session.space = 1;
    for (day, duration, total, fast, internal) in [
        (5, 80.2, 7482., 274.8, 331.7),
        (4, 74.2, 5943.9, 249.3, 334.4),
        (3, 72.8, 6205.6, 219.7, 342.4),
        (2, 73.2, 5404.7, 190.4, 274.3),
        (1, 86.1, 3564.7, 72.4, 212.3),
    ] {
        session.days_to_match = day;
        session.minutes = duration;
        let l = session.estimate(CentreBack, &p);
        assert!(
            (l.meters - total).abs() < 0.1
                && (l.fast - fast).abs() < 0.1
                && (l.srpe - internal).abs() < 0.1
        );
    }
    session.drill = Sprint;
    session.minutes = 60.;
    let peak = session.estimate(Striker, &p).peak_set;
    println!("Peak sprint-event metres {peak:.1}");
    assert!((63.18..=107.49).contains(&peak));
    assert_eq!(athlete(10.).sprint_distances(25., 5.5).0, 0.);
    assert_eq!(p.sprint_distances(10., 5.5).0, 0.);
}
#[test]
fn physical_response_to_reference_programmes() {
    // Full attendance and quality. No additional coach or competing workload.
    for pro in [false, true] {
        let mut p = athlete(if pro { 80. } else { 60. });
        let length = if pro { 20. } else { 30. };
        let base = p.sprint_time(length, 100.);
        let session = Session {
            pro,
            minutes: if pro { 60. } else { 90. },
            intensity: 1.,
            days_to_match: 3,
            space: 1,
            drill: Sprint,
        };
        for _ in 0..if pro { 8 } else { 12 } {
            let work = session.estimate(CentreMid, &p);
            p.develop(Sprint, work.sprint_dose, 1, pro);
        }
        let gain = base - p.sprint_time(length, 100.);
        println!(
            "{length} m improvement {gain:.3} s ({:.2}%)",
            gain / base * 100.
        );
        if pro {
            assert!((gain / base - 0.02).abs() < 0.002);
        } else {
            assert!((gain - 0.124).abs() < 0.01);
        }
    }
    let mut p = athlete(60.);
    let base = p.intermittent_speed();
    for _ in 0..9 {
        p.develop(Endurance, 1., 1, false);
    }
    let change = p.intermittent_speed() / base - 1.;
    println!("IFT improvement {:.2}%", change * 100.);
    assert!((change - 0.051).abs() < 0.003);
}
#[test]
fn recovery_after_ninety_minutes() {
    let mut g = Game::new();
    let ids = g.divisions[1].clone();
    for &id in &ids {
        for p in &mut g.teams[id].players {
            p.fitness = 100.;
        }
    }
    let mut losses = [0.; 4];
    let mut n = 0.;
    for i in 0..12 {
        let mut m = g.fixture([ids[i], ids[(i + 1) % 12]]);
        m.until(5400, &g.teams, None);
        for (s, id) in m.ids.iter().enumerate() {
            for (p, st) in m.stats[s].iter().enumerate() {
                if st.seconds != 5400 || p == m.line[s][0] {
                    continue;
                }
                let athlete = &g.teams[*id].players[p].profile;
                let baseline = athlete.sprint_time(20., 100.);
                let mut dev = Development::default();
                let mut short = dev.after_match(st, false);
                let mut fit = st.fit;
                for l in &mut losses {
                    *l += 100. * (athlete.sprint_time(20., fit) / baseline - 1.);
                    dev.recover_day(&mut short, athlete.endurance);
                    fit = 100. - short - dev.residual;
                }
                n += 1.;
            }
        }
    }
    let l = losses.map(|x| x / n);
    println!("20 m slowdown (%) for {n} full appearances at 0/24/48/72 h {l:.2?}");
    assert!((2.0..6.0).contains(&l[0]) && l[1] < 1.5 && l[1] > l[2] && l[2] > l[3] && l[3] < 0.5);
}
#[test]
fn actual_plans_scale_load_and_carry_it_into_the_next_fixture() {
    let g = Game::professional(0, 0);
    let play = |days, duration| {
        let mut team = g.teams[g.manager].clone();
        team.plan_settings.duration = [duration; 2];
        team.plan_settings.groups = false;
        team.train(
            Week([Passing, Sprint]),
            &g.live.stats[g.side()],
            days,
            false,
            &mut crate::model::Rng(1),
        );
        team.players[5].clone()
    };
    let normal = play(7, 1);
    let long = play(7, 2);
    let short = play(3, 1);
    assert!(
        normal.dev.block.unwrap().meters > short.dev.block.unwrap().meters
            && normal.fitness > short.fitness
    );
    assert!(normal.dev.block.unwrap().fast > 0. && normal.dev.block.unwrap().peak_set > 0.);
    assert!(
        long.dev.block.unwrap().srpe > normal.dev.block.unwrap().srpe
            && long.fitness < normal.fitness
    );
    assert!(long.profile.sprint > normal.profile.sprint);
}
