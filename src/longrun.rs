//! Simulates careers over many seasons and checks that the world stays believable.
//! Reads like a report: every season prints one line, the test checks the averages.
use crate::{
    model::{Game, Role},
    world::{Difficulty, Start, TIERS, division_tier, tier_level},
};
use std::collections::HashMap;

fn career(seed: u32, club: usize) -> Game {
    Game::create(Start {
        seed,
        club,
        level: Difficulty::Normal,
        challenge: Default::default(),
    })
}
fn mean(v: impl IntoIterator<Item = f32>) -> f32 {
    let (n, sum) = v.into_iter().fold((0., 0.), |(n, s), x| (n + 1., s + x));
    sum / f32::max(n, 1.)
}
/// Play the managed match quickly and let the assistant run the club.
pub fn autopilot(g: &mut Game) {
    if let Some(offers) = g.dismissed.clone() {
        g.take_over(offers[0]);
    }
    g.delegate_cards();
    g.live.until(5400, &g.teams, None);
    g.settle();
    g.next();
}
#[derive(Default)]
struct Season {
    /// Per tier: goals, home wins, draws, matches.
    results: [[f32; 4]; TIERS],
    favourites: [usize; TIERS],
    topflight: [usize; TIERS],
    place: usize,
    /// Players out injured per club on an average match day.
    hurt: f32,
}
fn play_season(g: &mut Game) -> Season {
    let year = g.year;
    let strongest: Vec<Vec<usize>> = g
        .divisions
        .iter()
        .map(|ids| {
            let mut ids = ids.clone();
            let best = |id: usize| {
                let t = &g.teams[id];
                mean(
                    t.lineup()
                        .iter()
                        .enumerate()
                        .map(|(s, &p)| t.players[p].rating(t.shape, s)),
                )
            };
            ids.sort_by(|&a, &b| best(b).total_cmp(&best(a)));
            ids
        })
        .collect();
    let mut s = Season::default();
    let mut rounds = 0.;
    while g.year == year {
        rounds += 1.;
        let out = g
            .teams
            .iter()
            .flat_map(|t| &t.players)
            .filter(|p| p.injury.is_some());
        s.hurt += out.count() as f32 / g.teams.len() as f32;
        if let Some(offers) = g.dismissed.clone() {
            g.take_over(offers[0]);
            continue;
        }
        if g.last_day() {
            g.delegate_cards();
            g.live.until(5400, &g.teams, None);
            g.settle();
            for (d, rounds) in g.history.iter().enumerate() {
                let r = &mut s.results[division_tier(d)];
                for line in rounds.iter().flatten() {
                    r[0] += line.score.iter().sum::<i32>() as f32;
                    r[1] += f32::from(line.score[0] > line.score[1]);
                    r[2] += f32::from(line.score[0] == line.score[1]);
                    r[3] += 1.;
                }
                let place = g
                    .table(d)
                    .iter()
                    .position(|id| *id == strongest[d][0])
                    .unwrap();
                s.favourites[division_tier(d)] += usize::from(place < 3);
                s.topflight[division_tier(d)] += 1;
            }
            s.place = g
                .table(g.league())
                .iter()
                .position(|id| *id == g.manager)
                .unwrap()
                + 1;
            g.next();
        } else {
            autopilot(g);
        }
    }
    s.hurt /= rounds;
    s
}
fn squad_facts(g: &Game) -> [f32; TIERS] {
    std::array::from_fn(|tier| {
        mean(
            g.teams
                .iter()
                .filter(|t| t.tier == tier)
                .flat_map(|t| &t.players)
                .map(|p| p.overall()),
        )
    })
}
fn watch(seed: u32, club: usize, seasons: usize) {
    let mut g = career(seed, club);
    let mut total = Season::default();
    let start = squad_facts(&g);
    println!(
        "season tier place money | mean rating by tier | age | keeper-field | goals | home% | top3"
    );
    for n in 1..=seasons {
        let before: HashMap<u32, usize> = g.club().players.iter().map(|p| (p.id, 0)).collect();
        let tier = g.club().tier;
        let s = play_season(&mut g);
        let books = g.books_closed;
        let stay = g
            .club()
            .players
            .iter()
            .filter(|p| before.contains_key(&p.id))
            .count();
        let sum = |k: usize| s.results.iter().map(|r| r[k]).sum::<f32>();
        let all = || g.teams.iter().flat_map(|t| &t.players);
        let facts = squad_facts(&g);
        println!(
            "{n:3}  t{tier} {:2} {:>10} in {:>9} out {:>9} squad {:2} stay {stay:2} | {:.1?} | {:.1} | {:+.1} | {:.2} | {:.1} | {}/{} | hurt {:.2} per club, free {}",
            s.place,
            g.club().money,
            books.income(),
            books.spending(),
            g.club().players.len(),
            facts,
            mean(all().map(|p| f32::from(p.age))),
            mean(
                all()
                    .filter(|p| p.role == Role::Keeper)
                    .map(|p| p.overall())
            ) - mean(
                all()
                    .filter(|p| p.role != Role::Keeper)
                    .map(|p| p.overall())
            ),
            sum(0) / sum(3),
            sum(1) / sum(3) * 100.,
            s.favourites.iter().sum::<usize>(),
            s.topflight.iter().sum::<usize>(),
            s.hurt,
            g.free.len(),
        );
        if std::env::var_os("DETAIL").is_some() {
            let of = |f: fn(&crate::profile::Profile) -> f32| {
                mean(
                    all()
                        .filter(|p| p.role != Role::Keeper)
                        .map(|p| f(&p.profile) - p.overall()),
                )
            };
            println!(
                "     against own rating: tackle {:.1} touch {:.1} dribble {:.1} pass {:.1} finish {:.1} composure {:.1} decision {:.1} position {:.1} sprint {:.1} endurance {:.1} strength {:.1} save {:.1}",
                of(|p| p.tackling),
                of(|p| p.touch),
                of(|p| p.dribbling),
                of(|p| p.passing),
                of(|p| p.finishing),
                of(|p| p.composure),
                of(|p| p.decision),
                of(|p| p.positioning),
                of(|p| p.sprint),
                of(|p| p.endurance),
                of(|p| p.strength),
                mean(
                    all()
                        .filter(|p| p.role == Role::Keeper)
                        .map(|p| p.profile.save() - p.overall())
                ),
            );
        }
        for t in 0..TIERS {
            for k in 0..4 {
                total.results[t][k] += s.results[t][k];
            }
            total.favourites[t] += s.favourites[t];
            total.topflight[t] += s.topflight[t];
        }
    }
    let start_save = std::time::Instant::now();
    let bytes = serde_json::to_vec(&g).unwrap().len();
    println!(
        "all: save file {:.1} MB in {:.0?}",
        bytes as f32 / 1e6,
        start_save.elapsed()
    );
    let end = squad_facts(&g);
    for (t, end) in end.iter().enumerate() {
        let r = total.results[t];
        println!(
            "tier {t}: rating {:.1} -> {:.1} (target {}), goals {:.2}, home {:.1}%, draws {:.1}%, favourite top 3: {:.0}%",
            start[t],
            end,
            tier_level(t),
            r[0] / r[3],
            r[1] / r[3] * 100.,
            r[2] / r[3] * 100.,
            total.favourites[t] as f32 / total.topflight[t] as f32 * 100.
        );
    }
    let goals = (0..TIERS).map(|t| total.results[t][0]).sum::<f32>()
        / (0..TIERS).map(|t| total.results[t][3]).sum::<f32>();
    let home = (0..TIERS).map(|t| total.results[t][1]).sum::<f32>()
        / (0..TIERS).map(|t| total.results[t][3]).sum::<f32>();
    let top = total.favourites.iter().sum::<usize>() as f32
        / total.topflight.iter().sum::<usize>() as f32;
    println!(
        "all: goals {goals:.2}, home wins {:.1}%, favourite in top three {:.0}%",
        home * 100.,
        top * 100.
    );
    for (t, end) in end.iter().enumerate() {
        assert!(
            (end - tier_level(t)).abs() < 3.5,
            "tier {t} drifted to {end}"
        );
    }
    assert!((2.5..3.3).contains(&goals));
    assert!((0.42..0.47).contains(&home));
    assert!((0.64..0.92).contains(&top));
}
#[test]
#[ignore = "thirty seasons take minutes; run before every release"]
fn thirty_seasons() {
    watch(11, 0, 30);
}
/// Somebody who knows the game: answers the opponent's plan, signs players who make the
/// team better, keeps the good ones and sells when the price is right.
pub fn skilled(g: &mut Game) {
    use crate::{
        market::Terms,
        rivals::{Tactics, reply},
        week::Topic,
        world::NEEDS,
    };
    if let Some(offers) = g.dismissed.clone() {
        g.take_over(offers[0]);
    }
    for i in 0..g.cards.len() {
        let choice = match g.cards[i].topic {
            Topic::Target => 2,
            Topic::Build { .. } => 0,
            Topic::Contract { wage, .. } => {
                if wage > g.board.wages() / 5 {
                    continue;
                }
                0
            }
            Topic::Approach { player, fee, .. } => {
                let p = g.club().players.iter().find(|p| p.id == player);
                let best = p.is_some_and(|p| p.overall() > g.club().level + 1.);
                usize::from(fee == 0 || best) * 2
            }
            _ => continue,
        };
        g.decide(i, choice);
    }
    if g.window() {
        // Make room: whoever neither plays nor promises anything has to go.
        while g.club().players.len() > 21 {
            let t = g.club();
            let weak = t
                .players
                .iter()
                .filter(|p| {
                    let better = t
                        .players
                        .iter()
                        .filter(|q| q.role == p.role && q.overall() > p.overall())
                        .count();
                    let need = NEEDS.iter().find(|n| n.0 == p.role).map_or(2, |n| n.1);
                    better + 1 >= need.max(2) && (p.age > 22 || p.potential < t.level + 2.)
                })
                .min_by(|a, b| a.overall().total_cmp(&b.overall()))
                .map(|p| p.id);
            if !weak.is_some_and(|id| g.release(id)) {
                break;
            }
        }
        for _ in 0..6 {
            let t = g.club();
            let spare = g.board.wages() - t.weekly_wages();
            let cash = t.money.min(g.board.purse()).max(0);
            let best = (0..g.candidates.len())
                .filter(|&i| {
                    let c = &g.candidates[i];
                    !c.closed
                        && c.wants.wage <= spare
                        && c.wants.fee <= cash
                        && t.players.len() < 26
                })
                .map(|i| {
                    let p = &g.candidates[i].player;
                    let mut own: Vec<f32> = t
                        .players
                        .iter()
                        .filter(|q| q.role == p.role)
                        .map(|q| q.overall())
                        .collect();
                    own.sort_by(|a, b| b.total_cmp(a));
                    // Better than the weakest starter of that position.
                    let starters = NEEDS.iter().find(|n| n.0 == p.role).map_or(1, |n| n.1 / 2);
                    let weakest = own.get(starters.max(1) - 1).copied().unwrap_or(0.);
                    let future = if p.age < 23 {
                        (p.potential - p.overall()).max(0.) * 0.25
                    } else {
                        0.
                    };
                    (p.overall() + future - weakest, i)
                })
                .max_by(|a, b| a.0.total_cmp(&b.0));
            let Some((gain, i)) = best else { break };
            if gain < 0.5 {
                break;
            }
            let terms = Terms {
                wage: g.candidates[i].wants.wage,
                ..g.candidates[i].wants
            };
            g.offer(i, terms);
        }
    }
    if let Some(what) = g.suggestion() {
        g.build(what);
    }
    g.delegate_cards();
    let plan = g
        .scouted()
        .map_or(Tactics::from(g.club()), |t| reply(t, t, true));
    let id = g.manager;
    let t = &mut g.teams[id];
    (t.shape, t.plan, t.press) = (plan.shape, plan.plan, plan.press);
    g.refresh_live();
    for minute in (600..=5400).step_by(600) {
        g.live.until(minute, &g.teams, Some(id));
        if let Some(t) = g.scouted() {
            let answer = reply(t, g.live.tactics[g.side()], false);
            let team = &mut g.teams[id];
            (team.plan, team.press) = (answer.plan, answer.press);
        }
    }
    g.settle();
    g.next();
}
/// What the squads of other clubs would cost the manager, compared with what the clubs earn.
#[test]
#[ignore = "checks that every division can afford its own players"]
fn squads_are_affordable() {
    let mut g = career(1, 0);
    for season in 0..4 {
        for tier in 0..TIERS {
            let rows: Vec<[f32; 5]> = g
                .teams
                .iter()
                .filter(|t| t.tier == tier && t.nation == 0)
                .map(|t| {
                    let cost: i32 = t
                        .players
                        .iter()
                        .map(|p| crate::club::local_wage(p.overall(), tier))
                        .sum();
                    [
                        t.strength() - t.level,
                        t.eleven() - t.level,
                        cost as f32,
                        t.wage_budget() as f32,
                        cost as f32 / t.wage_budget().max(1) as f32,
                    ]
                })
                .collect();
            let m: [f32; 5] = std::array::from_fn(|k| mean(rows.iter().map(|r| r[k])));
            println!(
                "season {season} tier {tier}: squad {:+.1}, eleven {:+.1} of level, cost {:.0}, budget {:.0}, ratio {:.2}",
                m[0], m[1], m[2], m[3], m[4]
            );
        }
        let year = g.year;
        while g.year == year {
            g.board.trust = 90.;
            autopilot(&mut g);
        }
    }
}
/// Where the strength of a squad comes from in one season: own growth, arrivals, departures.
#[test]
#[ignore = "explains differences between managed and other clubs"]
fn where_strength_comes_from() {
    for (way, name) in ["computer", "assistant", "skilled"].iter().enumerate() {
        let results: Vec<[f32; 9]> = std::thread::scope(|scope| {
            let list: Vec<_> = (1..=20u32)
                .map(|seed| {
                    scope.spawn(move || {
                        let club = seed as usize * 4 % 30;
                        let mut g = career(seed, if way == 0 { 89 } else { club });
                        let start = g.teams[club].players.clone();
                        let first = g.teams[club].eleven();
                        let promise = mean(start.iter().map(|p| f32::from(p.promise)));
                        let morale = mean(start.iter().map(|p| p.morale));
                        while !g.last_day() {
                            g.board.trust = 90.;
                            g.board.ultimatum = None;
                            if way == 2 {
                                skilled(&mut g);
                            } else {
                                autopilot(&mut g);
                            }
                        }
                        let t = &g.teams[club];
                        let find = |id: u32| t.players.iter().find(|p| p.id == id);
                        let stayed: Vec<f32> = start
                            .iter()
                            .filter_map(|p| find(p.id).map(|q| q.overall() - p.overall()))
                            .collect();
                        let gone = start.iter().filter(|p| find(p.id).is_none());
                        let came: Vec<f32> = t
                            .players
                            .iter()
                            .filter(|q| start.iter().all(|p| p.id != q.id))
                            .map(|q| q.overall() - t.level)
                            .collect();
                        [
                            first,
                            t.eleven(),
                            mean(stayed.iter().copied()),
                            gone.clone().count() as f32,
                            mean(gone.map(|p| p.overall() - t.level)),
                            came.len() as f32,
                            mean(came.iter().copied()),
                            promise,
                            morale,
                        ]
                    })
                })
                .collect();
            list.into_iter().map(|j| j.join().unwrap()).collect()
        });
        let all: [f32; 9] = std::array::from_fn(|k| {
            let list: Vec<f32> = results
                .iter()
                .map(|r| r[k])
                .filter(|v| v.is_finite())
                .collect();
            mean(list.iter().copied())
        });
        println!(
            "all {name}: eleven {:.1} -> {:.1}, growth of those who stayed {:+.2}, left {:.1} (at level {:+.1}), came {:.1} (at level {:+.1}), promise {:.2}, first morale {:.0}",
            all[0], all[1], all[2], all[3], all[4], all[5], all[6], all[7], all[8]
        );
    }
}
/// The same club in the same season, led by the computer, by the assistant and by a good manager.
#[test]
#[ignore = "compares managers over many seasons"]
fn what_a_manager_adds() {
    let mut sums = [[0.; 4]; 3];
    let jobs: Vec<(u32, usize)> = (1..=20)
        .map(|seed| (seed, seed as usize * 4 % 30))
        .collect();
    let results: Vec<[[f32; 4]; 3]> = std::thread::scope(|scope| {
        let list: Vec<_> = jobs
            .iter()
            .map(|&(seed, club)| {
                scope.spawn(move || {
                    std::array::from_fn(|way| {
                        // Somebody far away is managed while the computer leads the club.
                        let mut g = career(seed, if way == 0 { 89 } else { club });
                        let d = g.division_of(club);
                        let eleven = g.teams[club].eleven();
                        let (mut fit, mut n) = (0., 0.);
                        while !g.last_day() && g.manager != usize::MAX {
                            g.board.trust = 90.;
                            g.board.ultimatum = None;
                            fit += mean(g.teams[club].players.iter().map(|p| p.fitness));
                            n += 1.;
                            if way == 2 {
                                skilled(&mut g);
                            } else {
                                autopilot(&mut g);
                            }
                        }
                        let t = &g.teams[club];
                        let games = (t.wins + t.draws + t.losses) as f32;
                        let _ = d;
                        [
                            t.points as f32 / games,
                            fit / n,
                            t.eleven() - eleven,
                            mean(t.players.iter().map(|p| p.morale)),
                        ]
                    })
                })
            })
            .collect();
        list.into_iter().map(|j| j.join().unwrap()).collect()
    });
    for r in &results {
        for way in 0..3 {
            for k in 0..4 {
                sums[way][k] += r[way][k] / results.len() as f32;
            }
        }
    }
    for (way, name) in ["computer", "assistant", "skilled"].iter().enumerate() {
        let [points, fit, growth, morale] = sums[way];
        println!(
            "all {name}: points {points:.2}, fitness {fit:.1}, eleven {growth:+.2}, morale {morale:.0}"
        );
    }
}
/// The climb from the village to the top should be a long but possible road.
#[test]
#[ignore = "whole careers of a good manager"]
fn the_climb() {
    let seasons: usize = std::env::var("SEASONS").map_or(20, |v| v.parse().unwrap());
    let mut reached = vec![];
    let seeds = std::env::var("SEEDS").map_or(6, |v| v.parse().unwrap());
    let first = std::env::var("FIRST").map_or(1, |v| v.parse().unwrap());
    for seed in first..first + seeds {
        let mut g = career(seed, 0);
        let mut road = String::new();
        let mut top = None;
        for n in 1..=seasons {
            let year = g.year;
            while g.year == year {
                skilled(&mut g);
            }
            if std::env::var_os("DETAIL").is_some() {
                let mut all: Vec<f32> = g.divisions[g.league()]
                    .iter()
                    .map(|&id| g.teams[id].eleven())
                    .collect();
                all.sort_by(|a, b| b.total_cmp(a));
                let t = g.club();
                println!(
                    "season {n}: division {} eleven {:.1} (best {:.1}, second {:.1}, middle {:.1}) wealth {:.2} glory {:.0} wages {} of {} money {} players {} place {}",
                    g.league(),
                    t.eleven(),
                    all[0],
                    all[1],
                    all[all.len() / 2],
                    t.wealth,
                    g.glory,
                    t.weekly_wages(),
                    g.board.wages(),
                    t.money,
                    t.players.len(),
                    g.chronicle.last().unwrap().place
                );
            }
            let last = g.chronicle.last().unwrap();
            road += &format!("{}:{} ", last.division, last.place);
            if g.club().tier == 5 && top.is_none() {
                top = Some(n);
            }
        }
        println!(
            "season seed {seed}: top after {top:?}, clubs {}, fame {:.0}, glory {:.0}, money {}, squad {} level {:.0} eleven {:.0} | {road}",
            g.stations.len(),
            g.fame,
            g.glory,
            g.club().money,
            g.club().players.len(),
            g.club().level,
            g.club().eleven(),
        );
        reached.extend(top);
    }
    println!("all reached the top after {reached:?}");
}
/// How the goals are shared out: the best scorers of every division.
#[test]
#[ignore = "prints scorer tables"]
fn who_scores() {
    let seasons: usize = std::env::var("SEASONS").map_or(6, |v| v.parse().unwrap());
    let mut g = career(11, 0);
    let mut best = vec![vec![]; g.divisions.len()];
    let mut usual = vec![];
    for _ in 0..seasons {
        let year = g.year;
        let divisions = g.divisions.clone();
        while g.year == year {
            skilled(&mut g);
        }
        for (d, ids) in divisions.iter().enumerate() {
            let mut rates: Vec<(u16, u16)> = (g.teams.iter().flat_map(|t| &t.players))
                .chain(&g.free)
                .filter_map(|p| p.seasons.last().map(|s| (p.role, s)))
                .filter(|(_, s)| s.year == year && ids.contains(&s.club))
                .map(|(role, s)| {
                    if role == crate::model::Role::Striker && s.games > 15 {
                        usual.push(f32::from(s.goals) / f32::from(s.games));
                    }
                    (s.goals, s.games)
                })
                .collect();
            rates.sort_by(|a, b| b.cmp(a));
            best[d].extend(rates.into_iter().take(1));
        }
    }
    for (d, tops) in best.iter().enumerate() {
        println!("tier {d}: {tops:?}");
    }
    usual.sort_by(f32::total_cmp);
    let at = |q: f32| usual[((usual.len() - 1) as f32 * q) as usize];
    println!(
        "all: strikers median {:.2}, best tenth {:.2}, best {:.2}",
        at(0.5),
        at(0.9),
        at(1.)
    );
}
/// Plays a long career and keeps it, for pictures and for trying things out.
/// SAVE=file SEED=6 SEASONS=22 DAYS=8
#[test]
#[ignore = "writes a save file"]
fn a_career_to_look_at() {
    let number = |name: &str, usual| std::env::var(name).map_or(usual, |v| v.parse().unwrap());
    let mut g = career(number("SEED", 6) as u32, 0);
    let end = g.year + number("SEASONS", 22);
    while g.year < end {
        skilled(&mut g);
    }
    for _ in 0..number("DAYS", 8) {
        skilled(&mut g);
    }
    let file = std::env::var("SAVE").expect("SAVE names the file to write");
    std::fs::write(file, serde_json::to_vec(&g).unwrap()).unwrap();
}
/// How boards treat a manager who leaves everything to the assistant.
#[test]
#[ignore = "many careers for tuning the board"]
fn many_boards() {
    let levels = [
        Difficulty::Relaxed,
        Difficulty::Normal,
        Difficulty::Demanding,
    ];
    let mut sacks = [0; 3];
    for (n, level) in levels.into_iter().enumerate() {
        let (mut seasons, mut reached, mut warned, mut offers, mut red) = (0, 0, 0, 0, 0);
        let mut by_tier = [0; TIERS];
        for (seed, club) in [(1, 0), (2, 30), (3, 45), (4, 58), (5, 70), (6, 85)] {
            let mut g = Game::create(Start {
                seed,
                club,
                level,
                challenge: Default::default(),
            });
            let mut ultimatum = false;
            for _ in 0..6 {
                let year = g.year;
                while g.year == year {
                    if let Some(jobs) = g.dismissed.clone() {
                        sacks[n] += 1;
                        by_tier[g.club().tier] += 1;
                        g.take_over(jobs[0]);
                        continue;
                    }
                    offers += g
                        .cards
                        .iter()
                        .filter(|c| matches!(c.topic, crate::week::Topic::Job { .. }))
                        .count();
                    warned += usize::from(g.board.ultimatum.is_some() && !ultimatum);
                    ultimatum = g.board.ultimatum.is_some();
                    autopilot(&mut g);
                    red += usize::from(g.club().money < 0);
                }
                seasons += 1;
                let last = g.chronicle.last().unwrap();
                reached += usize::from(last.place <= last.target);
            }
            println!(
                "season {level:?} seed {seed}: tier {} fame {:.0} trust {:.0} money {} stations {}",
                g.club().tier,
                g.fame,
                g.board.trust,
                g.club().money,
                g.stations.len()
            );
        }
        println!(
            "all {level:?}: {seasons} seasons, target reached {reached}, ultimatums {warned}, sacked {} {by_tier:?}, offers {offers}, weeks in debt {red}",
            sacks[n]
        );
    }
    assert!(sacks[0] <= sacks[1] && sacks[1] <= sacks[2] + 1);
}
#[test]
#[ignore = "a few seasons for quick tuning"]
fn few_seasons() {
    let of = |key: &str, usual: usize| std::env::var(key).map_or(usual, |v| v.parse().unwrap());
    watch(of("SEED", 12) as u32, of("CLUB", 0), of("SEASONS", 4));
}
