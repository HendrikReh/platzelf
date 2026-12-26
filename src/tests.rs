use super::{model::*, pitch::*};
#[test]
fn balance() {
    let g = Game::new();
    let mut total = [0.; 6];
    for seed in 0..100 {
        let mut m = Match::new([0, 11], &g.teams, seed, false);
        m.until(5400, &g.teams, None);
        total[0] += m.score.iter().sum::<i32>() as f32;
        total[1] += m.shots.iter().sum::<u32>() as f32;
        total[2] += m.fouls.iter().sum::<u32>() as f32;
        total[3] += m.stats[0].iter().map(|s| s.meters).sum::<f32>() / 1000.;
        total[4] += m.possession[0] as f32 / 54.;
        total[5] += m.passes.iter().sum::<u32>() as f32;
    }
    println!(
        "goals, shots, fouls, km, home possession, passes = {:?}",
        total.map(|n| n / 100.)
    );
    assert!((150.0..500.0).contains(&total[0]));
    assert!((1400.0..3700.0).contains(&total[1]));
}
#[test]
fn season_and_promotion() {
    let mut g = Game::new();
    for league in 0..2 {
        let mut seen = std::collections::HashSet::new();
        for d in 0..22 {
            let f = g.fixtures(d);
            for &pair in &f[league * 6..league * 6 + 6] {
                assert!(seen.insert(pair));
            }
        }
        assert_eq!(seen.len(), 132);
    }
    for d in 0..22 {
        assert_eq!(g.day, d);
        assert!(g.live.ids.contains(&g.manager));
        for (s, &id) in g.live.ids.iter().enumerate() {
            for &p in &g.live.line[s] {
                assert_eq!(g.teams[id].players[p].ban, 0);
            }
        }
        g.live.until(5400, &g.teams, Some(g.manager));
        g.settle();
        g.settle();
        assert_eq!(g.history[d].len(), 12);
        for team in &g.teams {
            assert_eq!(team.wins + team.draws + team.losses, d as i32 + 1);
            assert_eq!(
                team.gf,
                team.players.iter().map(|p| p.goals as i32).sum::<i32>()
            );
        }
        if d < 21 {
            g.next(None)
        }
    }
    let up = g.table(0)[..2].to_vec();
    let down = g.table(1)[10..].to_vec();
    g.next(Some(7));
    assert!(up.iter().all(|i| g.divisions[1].contains(i)));
    assert!(down.iter().all(|i| g.divisions[0].contains(i)));
    assert_eq!((g.day, g.year, g.manager), (0, 2027, 7));
    assert!(g.history.is_empty() && g.live.ids.contains(&7));
}
#[test]
fn match_replay() {
    let mut g = Game::new();
    g.live.until(2123, &g.teams, Some(0));
    let mut restored: Game = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
    for game in [&mut g, &mut restored] {
        game.live.until(5400, &game.teams, Some(0));
        assert_eq!(game.live.possession.iter().sum::<u32>(), 5400);
        for team in &game.live.stats {
            for p in team {
                assert_eq!(p.seconds, p.heat.iter().map(|&v| v as u32).sum::<u32>());
            }
        }
    }
    assert_eq!(
        serde_json::to_vec(&g).unwrap(),
        serde_json::to_vec(&restored).unwrap()
    );
}
#[test]
fn cards_and_bench() {
    let mut g = Game::new();
    g.live.until(90, &g.teams, Some(0));
    let off = g.live.line[0][7];
    let sub = (0..18).find(|p| !g.live.line[0].contains(p)).unwrap();
    assert!(g.live.swap(0, 7, sub, &g.teams));
    assert!(!g.live.swap(0, 7, off, &g.teams));
    g.teams[0].players[off].yellow = 4;
    g.live.stats[0][off].yellow = 1;
    g.live.until(5400, &g.teams, Some(0));
    g.settle();
    g.next(None);
    assert_eq!(g.teams[0].players[off].ban, 1);
    assert!(!g.live.line[g.side()].contains(&off));
}
#[test]
fn controls_and_autosave() {
    use bevy_egui::egui::{self, Event, Modifiers, PointerButton, RawInput, Rect, pos2, vec2};
    let path = std::env::temp_dir().join(format!("platzelf-test-{}.json", std::process::id()));
    let mut app = super::AppState::new(path.clone());
    let ctx = egui::Context::default();
    let frame = |app: &mut super::AppState, events| {
        let raw = RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0., 0.), vec2(1160., 774.))),
            events,
            ..Default::default()
        };
        let _ = ctx.run(raw, |ctx| {
            super::ui::render(ctx, app, egui::TextureId::User(0))
        });
    };
    let click = |app: &mut super::AppState, x, y| {
        let pos = pos2(x, y);
        for pressed in [true, false] {
            frame(
                app,
                vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    },
                ],
            );
        }
    };
    frame(&mut app, vec![]);
    use crate::preferences::{Page, Preferences};
    app.menu(Page::Home);
    click(&mut app, 150., 585.);
    assert_eq!(app.desktop.page, Page::Settings);
    click(&mut app, 550., 250.);
    assert!(!app.desktop.prefs.sound);
    click(&mut app, 812., 527.);
    assert_eq!(Preferences::read(&path).inches, 38);
    click(&mut app, 803., 255.);
    assert!(app.desktop.preview_sound && app.desktop.prefs.sound);
    click(&mut app, 805., 174.);
    click(&mut app, 345., 585.);
    assert_eq!(app.desktop.page, Page::About);
    click(&mut app, 805., 174.);
    click(&mut app, 160., 647.);
    assert_eq!(app.desktop.page, Page::Exit);
    click(&mut app, 360., 580.);
    assert_eq!(app.desktop.page, Page::Play);
    std::fs::remove_file(path.with_extension("settings.json")).unwrap();
    click(&mut app, 976., 183.);
    assert_eq!(app.g.teams[0].shape, 1);
    click(&mut app, 174., 270.);
    click(&mut app, 500., 223.);
    assert!(app.g.teams[0].runs[1].is_some());
    click(&mut app, 375., 29.);
    click(&mut app, 260., 100.);
    assert!(app.screen.profiles);
    for column in 0..3 {
        for row in 0..5 {
            click(
                &mut app,
                460. + 250. * column as f32,
                327. + row as f32 * 46.,
            );
        }
    }
    click(&mut app, 130., 100.);
    assert!(!app.screen.profiles);
    click(&mut app, 580., 100.);
    assert!(app.g.teams[0].delegate);
    click(&mut app, 590., 29.);
    click(&mut app, 830., 655.);
    assert_eq!(app.g.teams[0].money, 17500);
    assert_eq!(app.g.teams[0].debt, 22);
    click(&mut app, 264., 29.);
    click(&mut app, 195., 725.);
    assert!(app.running);
    app.tick(0.5);
    assert_eq!(app.g.live.time, 4);
    click(&mut app, 704., 724.);
    assert!(!app.running);
    assert_eq!(app.g.live.time, 2700);
    let saved = super::AppState::new(path.clone());
    assert_eq!(saved.g.live.time, 2700);
    click(&mut app, 865., 99.);
    click(&mut app, 1075., 255.);
    click(&mut app, 704., 724.);
    assert_eq!(app.g.live.spells.len(), 2);
    click(&mut app, 966., 711.);
    assert_eq!(app.screen.page, 4);
    let suggested = crate::training::recommend(&app.g.reports).unwrap().plan;
    click(&mut app, 915., 332.);
    assert_eq!(app.g.week(), suggested);
    for (j, d) in suggested.0.iter().enumerate() {
        if crate::training::DRILLS[6..].contains(d) {
            click(&mut app, 1060., 455. + j as f32 * 131.);
        }
    }
    click(&mut app, 917., 485.);
    click(&mut app, 803., 620.);
    assert_eq!(
        app.g.week().0,
        [
            crate::training::Drill::Technique,
            crate::training::Drill::Recovery
        ]
    );
    assert_eq!(super::AppState::new(path.clone()).g.week(), app.g.week());
    click(&mut app, 1030., 100.);
    assert_eq!(app.screen.page, 0);
    click(&mut app, 1095., 103.);
    click(&mut app, 1045., 160.);
    assert_eq!(app.screen.panel, 3);
    for x in [875., 975., 1075.] {
        click(&mut app, x, 416.);
    }
    assert_eq!(app.g.history.len(), 1);
    assert_eq!(app.g.teams[0].debt, 21);
    assert_eq!(app.g.teams[0].practice, 0);
    assert!(app.g.training_due);
    assert_eq!(app.g.live.subs[0], 3);
    for x in [375., 490., 590., 264.] {
        click(&mut app, x, 29.);
    }
    click(&mut app, 705., 725.);
    assert_eq!(app.g.day, 1);
    assert_eq!(app.g.teams[0].practice, 2);
    for _ in 1..22 {
        app.g.live.until(5400, &app.g.teams, Some(app.g.manager));
        app.g.settle();
        if app.g.day < 21 {
            app.g.next(None);
        }
    }
    let year = app.g.year;
    click(&mut app, 705., 725.);
    assert_eq!(app.desktop.page, Page::Season);
    assert_eq!(app.g.year, year);
    click(&mut app, 750., 578.);
    assert_eq!(app.desktop.page, Page::Play);
    assert_eq!(app.g.year, year + 1);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn tactics_change_play_and_heatmap() {
    let mut g = Game::new();
    let mut baseline = g.live.clone();
    baseline.until(1300, &g.teams, None);
    g.teams[0].runs[5] = Some([78., 33.]);
    g.teams[0].practice = 10;
    g.live.until(1300, &g.teams, None);
    let p = g.live.line[0][5];
    assert_ne!(baseline.stats[0][p].heat, g.live.stats[0][p].heat);
    assert_ne!(baseline.possession, g.live.possession);
}
#[test]
fn unreadable_save_is_protected() {
    let path = std::env::temp_dir().join(format!("platzelf-invalid-{}.json", std::process::id()));
    std::fs::write(&path, "partial").unwrap();
    let mut app = super::AppState::new(path.clone());
    app.dirty = true;
    app.save();
    assert!(app.locked);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "partial");
    std::fs::remove_file(path).unwrap();
}

#[test]
fn tactical_periods_follow_play_and_reconcile_with_the_match() {
    let mut g = Game::new();
    let mut m = Match::new([11, 0], &g.teams, 9123, false);
    m.until(720, &g.teams, Some(0));
    // Three changes during the same pause produce just one new spell.
    g.teams[0].shape = 1;
    g.teams[0].plan = 2;
    g.teams[0].press = 2;
    m.until(2700, &g.teams, Some(0));
    m.until(3600, &g.teams, Some(0));
    g.teams[0].runs[8] = Some([80., 8.]);
    m.until(5400, &g.teams, Some(0));
    assert_eq!(
        m.spells
            .iter()
            .map(|s| (s.start, s.duration))
            .collect::<Vec<_>>(),
        vec![(0, 720), (720, 2880), (3600, 1800)]
    );
    assert_eq!(
        m.spells.iter().map(|s| s.possession).sum::<u32>(),
        m.possession[1]
    );
    for s in 0..2 {
        let xg = m.spells.iter().map(|spell| spell.xg[s]).sum::<f32>();
        assert!((xg - m.xg[1 - s]).abs() < 0.0001);
    }
    let before = &m.spells[0];
    let mut longer = before.clone();
    for count in &mut longer.positions {
        *count *= 2;
    }
    assert_eq!(longer.change_from(before), [0.; 150]);
    longer.positions.fill(0);
    longer.positions[0] = 100;
    assert_eq!(longer.final_third(1), 1.);
    assert_eq!(longer.final_third(0), 0.);
    let diff = m.spells[1].change_from(before);
    assert!(diff.iter().sum::<f32>().abs() < 0.0001);
    assert!(diff.iter().any(|&v| v > 0.001));
    let bytes = serde_json::to_vec(&m).unwrap();
    let loaded: Match = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(loaded.spells[1].change_from(&loaded.spells[0]), diff);
}

#[test]
fn previous_saves_keep_their_heatmaps_without_inventing_tactics() {
    let mut g = Game::new();
    g.live.until(1300, &g.teams, Some(0));
    let mut json = serde_json::to_value(&g).unwrap();
    json["live"].as_object_mut().unwrap().remove("spells");
    let mut restored: Game = serde_json::from_value(json).unwrap();
    assert!(restored.live.spells.is_empty());
    assert_eq!(g.live.stats[0][0].heat, restored.live.stats[0][0].heat);
    restored.live.until(1400, &restored.teams, Some(0));
    assert_eq!(restored.live.spells[0].start, 1300);
    assert_eq!(restored.live.spells[0].duration, 100);
}

#[test]
fn report_and_plan_follow_the_manager_across_fixtures() {
    use crate::training::{Drill::*, Week};
    let mut g = Game::new();
    let plan = Week([Recovery, Finishing]);
    for day in 1..=7 {
        let s = g.side();
        let initial = g.teams[g.manager].players[0].skill;
        let prepared = g.teams[g.manager].training;
        g.live.until(5400, &g.teams, Some(g.manager));
        let mut expected = g.teams[g.manager].clone();
        expected.train(plan, &g.live.stats[s], 7, false);
        g.settle();
        let report = g.reports.last().unwrap();
        assert_eq!(report.home, s == 0);
        assert_eq!(report.prepared, prepared);
        assert_eq!(report.goals, [g.live.score[s], g.live.score[1 - s]]);
        assert_eq!(report.opponent, g.live.ids[1 - s]);
        assert_eq!(report.round, day);
        assert_eq!(g.reports.len(), day.min(5));
        assert_eq!(g.teams[g.manager].players[0].skill, initial);
        g.planned = Some(plan);
        g = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
        assert_eq!(g.week(), plan);
        assert!(g.training_due);
        g.next(None);
        assert_eq!(g.live.stats[g.side()][0].start, expected.players[0].fitness);
        assert_eq!(g.teams[g.manager].training, plan);
        assert!(!g.training_due);
        let once = g.teams[g.manager].players[0].skill;
        assert_eq!(once, initial);
        assert_eq!(g.teams[g.manager].blocks, day);
        g.next(None);
        assert_eq!(once, g.teams[g.manager].players[0].skill);
    }
    assert_eq!(g.reports[0].round, 3);
}

#[test]
fn legacy_training_translates_without_training_twice() {
    use crate::training::{Drill, Week};
    let mut g = Game::new();
    g.live.until(5400, &g.teams, Some(g.manager));
    g.settle();
    let mut old = serde_json::to_value(&g).unwrap();
    for field in ["planned", "reports", "training_due"] {
        old.as_object_mut().unwrap().remove(field);
    }
    old["teams"][0]["training"] = 2.into();
    let mut loaded: Game = serde_json::from_value(old).unwrap();
    loaded.add_report();
    let skill = loaded.teams[0].players[3].skill;
    assert_eq!(loaded.teams[0].training, Week([Drill::Endurance; 2]));
    assert_eq!(loaded.reports.len(), 1);
    loaded.next(None);
    assert_eq!(loaded.teams[0].players[3].skill, skill);
}

#[test]
fn recommendations_distinguish_chance_creation_conversion_and_workload() {
    use crate::training::{Drill::*, Report, Week, recommend};
    assert!(recommend(&[]).is_none());
    let mut r = Report {
        people: vec![],
        days: 7,
        tactic: 1,
        europe: false,
        round: 1,
        opponent: 5,
        home: false,
        goals: [0, 1],
        shots: [10, 8],
        xg: [0.6, 1.],
        possession: 52.,
        tired: 0,
        load: 23.,
        prepared: Week::default(),
    };
    let advice = |report: &Report| recommend(std::slice::from_ref(report)).unwrap().plan.0;
    assert_eq!(advice(&r)[0], Technique);
    r.xg[0] = 1.7;
    assert!(!advice(&r).contains(&Finishing));
    assert_eq!(
        recommend(&[r.clone(), r.clone(), r.clone()])
            .unwrap()
            .plan
            .0[0],
        Finishing
    );
    r.tired = 4;
    r.xg[1] = 2.;
    assert_eq!(advice(&r), [Recovery, Defence]);
    let old = r.clone();
    r.tired = 0;
    r.xg[1] = 0.5;
    r.goals[0] = 2;
    r.possession = 42.;
    assert!(!advice(&r).contains(&Passing));
    r.load = 34.;
    r.people = vec![crate::analysis::Performance {
        received: 20,
        lost: 9,
        exits: 6,
        ..Default::default()
    }];
    let recent = recommend(&[old, r.clone(), r.clone(), r]).unwrap();
    assert_eq!(recent.games, 4);
    assert_eq!(recent.plan.0, [Passing, Endurance]);
}

#[test]
fn targeted_training_has_specific_effects() {
    use crate::training::Drill::*;
    let g = Game::new();
    let start = &g.teams[0].players[9].profile;
    let mut trained = start.clone();
    trained.develop(Finishing, 1., 1, false);
    assert!(trained.finishing > start.finishing);
    assert_eq!(trained.penalty, start.penalty);
    trained.develop(Endurance, 1., 1, false);
    assert_eq!(trained.sprint, start.sprint);
    let mut wide = start.clone();
    wide.develop(Passing, 1., 2, false);
    let mut tight = start.clone();
    tight.develop(Passing, 1., 0, false);
    assert!(wide.sprint > tight.sprint && tight.touch > wide.touch);
    let mut high = start.clone();
    high.finishing = 95.;
    high.develop(Finishing, 1., 1, false);
    assert!(high.finishing - 95. < trained.finishing - start.finishing);
    let mut keeper = g.teams[0].players[0].profile.clone();
    let save = keeper.save();
    keeper.distribution += 10.;
    assert_eq!(keeper.save(), save);
    keeper.reflex += 5.;
    assert!(keeper.save() > save);
}

#[test]
fn profiles_survive_legacy_migration_and_training() {
    use crate::training::Drill::*;
    let g = Game::new();
    let mut old = serde_json::to_value(&g).unwrap();
    for team in old["teams"].as_array_mut().unwrap() {
        for p in team["players"].as_array_mut().unwrap() {
            p.as_object_mut().unwrap().remove("profile");
        }
    }
    let mut loaded: Game = serde_json::from_value(old).unwrap();
    loaded.init_profiles();
    assert_eq!(
        serde_json::to_vec(&loaded).unwrap(),
        serde_json::to_vec(&g).unwrap()
    );
    for team in &g.teams {
        for p in &team.players {
            let s = &p.profile;
            assert_eq!(s.left_foot > s.right_foot, p.left);
            assert!((166..=197).contains(&s.height));
            assert!((60..=110).contains(&s.weight));
            let mut trained = s.clone();
            for d in [
                Technique, Defence, Finishing, Passing, Endurance, WeakFoot, SetPieces, Sprint,
            ] {
                trained.develop(d, 1., 1, false);
            }
            assert_eq!((trained.height, trained.weight), (s.height, s.weight));
            assert!(
                (trained.left_foot - trained.right_foot).abs() < (s.left_foot - s.right_foot).abs()
            );
            assert!(
                trained.dribbling > s.dribbling
                    && trained.tackling > s.tackling
                    && trained.passing > s.passing
            );
            assert!(
                trained.heading > s.heading
                    && trained.sprint > s.sprint
                    && trained.endurance > s.endurance
            );
            assert!(
                trained.corner > s.corner
                    && trained.throw_in > s.throw_in
                    && trained.free_kick > s.free_kick
                    && trained.penalty > s.penalty
            );
        }
    }
    let mut s = loaded.teams[0].players[1].profile.clone();
    s.height = 170;
    s.weight = 70;
    s.heading = 60.;
    let reach = s.aerial();
    s.height = 190;
    assert!(s.aerial() > reach);
    let sprint = s.sprint;
    let shoulder = s.contact();
    s.weight = 90;
    assert!(s.contact() > shoulder && s.sprint == sprint);
    let mut p = g.teams[0].players[2].clone();
    p.profile.left_foot = 95.;
    p.profile.right_foot = 15.;
    assert!(p.rating(0, 1) > p.rating(0, 4));
    assert!(p.rating_at(0, 1, 95.) > p.rating_at(0, 1, 55.));
}

#[test]
fn specialists_and_restart_events_reconcile() {
    use crate::restarts::{EVENTS, Restart::*};
    let mut g = Game::new();
    let specialists = |m: &Match, team: &[Team]| m.specialist(team, 0, Penalty, None);
    for p in &mut g.teams[0].players {
        p.profile.penalty = 30.;
    }
    let id = g.live.line[0][7];
    g.teams[0].players[id].profile.penalty = 99.;
    assert_eq!(specialists(&g.live, &g.teams), 7);
    g.live.line[0][7] = 99;
    assert_ne!(specialists(&g.live, &g.teams), 7);
    let mut totals = [0; 5];
    for seed in 0..60 {
        let mut m = Match::new([0, 11], &g.teams, seed, false);
        m.until(5400, &g.teams, Some(0));
        for s in 0..2 {
            for kind in EVENTS {
                let recorded = m.stats[s]
                    .iter()
                    .map(|p| p.restarts[kind as usize] as usize)
                    .sum::<usize>();
                assert_eq!(
                    recorded,
                    m.log
                        .iter()
                        .filter(|e| e.side == s && e.label == kind.label())
                        .count()
                );
                totals[kind as usize] += recorded;
            }
            assert_eq!(
                m.fouls[1 - s],
                m.stats[s]
                    .iter()
                    .map(|p| u32::from(
                        p.restarts[FreeKick as usize] + p.restarts[Penalty as usize]
                    ))
                    .sum::<u32>()
            );
            assert_eq!(
                m.shots[s] as usize,
                m.log
                    .iter()
                    .filter(|e| e.side == s && matches!(e.label.as_str(), "Tor" | "Schuss"))
                    .count()
            );
            assert_eq!(
                m.score[s],
                m.stats[s].iter().map(|p| i32::from(p.goals)).sum::<i32>()
            );
        }
    }
    println!("60 games, free kicks / penalties / corners / throws / headed attempts: {totals:?}");
    assert!(totals.into_iter().all(|n| n > 0));
}

#[test]
fn repeated_efforts_and_recovery() {
    use crate::training::{Drill::*, Week};
    let mut g = Game::new();
    let mut p = g.teams[0].players[5].profile.clone();
    p.sprint = 92.;
    let cost = |speed| {
        let mut st = Stat {
            fit: 100.,
            ..Default::default()
        };
        let mut pos = [0., 0.];
        for _ in 0..5 {
            let goal = [pos[0] + 20., 0.];
            for _ in 0..12 {
                st.advance(&mut pos, goal, speed, &p);
            }
        }
        st
    };
    let steady = cost(2.);
    let burst = cost(8.);
    assert_eq!(steady.meters, burst.meters);
    assert!(burst.fit < steady.fit && burst.motion.sprints >= 5 && burst.motion.stops > 0);
    g.teams[0].runs[5] = Some([95., 8.]);
    let winger = g.live.line[0][5];
    g.live.until(5400, &g.teams, Some(0));
    assert!(g.live.actions.iter().any(|e| e.side == 0
        && e.player == winger
        && e.own
        && e.kind == crate::analysis::Kind::Sprint));
    let run = |plan, days| {
        let mut t = g.teams[0].clone();
        t.pro = true;
        t.plan_settings.groups = false;
        t.train(Week(plan), &g.live.stats[0], days, false);
        t
    };
    let early = run([Sprint, Recovery], 7);
    let late = run([Recovery, Sprint], 7);
    let rushed = run([Recovery, Sprint], 3);
    assert!(early.players[winger].fitness > late.players[winger].fitness);
    assert!(late.players[winger].fitness > rushed.players[winger].fitness);
    let reserve = g.live.stats[0]
        .iter()
        .position(|st| st.seconds == 0)
        .unwrap();
    assert!(rushed.players[reserve].fitness > rushed.players[winger].fitness);
    let mut team = g.teams[0].clone();
    team.plan_settings.groups = false;
    let absent = (0..18).find(|&i| !team.attends(i, 0)).unwrap();
    let sprint = team.players[absent].profile.sprint;
    team.train(Week([Sprint, Recovery]), &g.live.stats[0], 7, false);
    assert_eq!(team.players[absent].profile.sprint, sprint);
}

#[test]
fn full_professional_calendar_and_european_knockouts() {
    use std::collections::HashSet;
    let mut g = Game::professional(2, 0);
    let e = g.europe.as_ref().unwrap();
    let pairs: Vec<_> = (0..8).flat_map(|k| e.pairs(k)).collect();
    for &id in &e.entries {
        let opponents: HashSet<_> = pairs
            .iter()
            .filter(|p| p.contains(&id))
            .map(|p| p[usize::from(p[0] == id)])
            .collect();
        assert_eq!(opponents.len(), 8);
        assert!(opponents.iter().all(|opp| opp / 18 != id / 18));
        assert_eq!(pairs.iter().filter(|p| p[0] == id).count(), 4);
    }
    let mut europe = 0;
    let mut expected = vec![];
    while g.year == 2026 {
        let euro = g.continental();
        let before = g.teams[g.manager].points;
        let blocks = g.teams[g.manager].blocks;
        assert!(g.live.ids.contains(&g.manager));
        assert_eq!(g.live.stats[0].len(), 25);
        if euro {
            europe += 1;
            assert_eq!(g.gap(g.manager), 4);
        }
        g.live.until(5400, &g.teams, Some(g.manager));
        g.settle();
        g.settle();
        if euro {
            assert_eq!(before, g.teams[g.manager].points);
        }
        if europe == 1 && euro {
            let bytes = serde_json::to_vec(&g).unwrap();
            g = serde_json::from_slice(&bytes).unwrap();
            assert!(g.training_due && g.continental());
        }
        if g.day == 33 {
            let e = g.europe.as_ref().unwrap();
            assert_eq!(
                e.results.iter().map(Vec::len).collect::<Vec<_>>(),
                [18, 18, 18, 18, 18, 18, 18, 18, 8, 8, 8, 8, 4, 4, 2, 2, 1]
            );
            assert_eq!(e.winners.len(), 1);
            for t in &g.teams {
                assert_eq!(t.wins + t.draws + t.losses, 34);
                assert_eq!(
                    t.gf,
                    t.players
                        .iter()
                        .map(|p| (p.goals - p.euro_goals) as i32)
                        .sum::<i32>()
                );
            }
            expected = (0..6).flat_map(|i| g.table(i)[..6].to_vec()).collect();
        }
        g.next(None);
        assert_eq!(g.teams[g.manager].blocks, blocks + 1);
    }
    assert!(europe >= 8);
    assert_eq!(g.day, 0);
    assert!(
        expected
            .iter()
            .all(|id| g.europe.as_ref().unwrap().entries.contains(id))
    );
}

#[test]
fn competition_running_demands_and_map_reconciliation() {
    for g in [Game::new(), Game::professional(0, 0)] {
        let mut totals = [0.; 7];
        for seed in 0..20 {
            let mut m = Match::new([0, 5], &g.teams, seed, g.europe.is_some());
            m.until(5400, &g.teams, Some(0));
            let report = crate::training::Report::new(&m, 0, 1, g.week());
            for (id, st) in m.stats[0].iter().enumerate() {
                let v = &report.people[id];
                assert_eq!(
                    v.sprints as usize,
                    m.actions
                        .iter()
                        .filter(|e| e.side == 0
                            && e.player == id
                            && e.kind == crate::analysis::Kind::Sprint)
                        .count()
                );
                assert!(v.lost + v.exits <= v.received);
                totals[0] += st.meters;
                totals[1] += st.motion.fast_m;
                totals[2] += st.motion.sprints as f32;
                totals[3] += st.motion.stops as f32;
                totals[4] += st.start - st.fit;
                totals[5] += st.motion.sprint_m;
            }
            totals[6] += m.shots[0] as f32;
            assert_eq!(
                report
                    .people
                    .iter()
                    .map(|p| u32::from(p.shots))
                    .sum::<u32>(),
                m.shots[0]
            );
        }
        assert!(totals[5] > 0. && totals[5] < totals[1] && totals[1] < totals[0] * 0.15);
        println!(
            "pro {} metres, fast metres, sprint count, stops, fitness spent, sprint metres, shots per team {:?}",
            g.europe.is_some(),
            totals.map(|v| v / 20.)
        );
    }
}

#[test]
fn separate_careers_and_suspensions() {
    let path = std::env::temp_dir().join(format!("platzelf-switch-{}.json", std::process::id()));
    let mut a = super::AppState::new(path.clone());
    a.g.live.until(477, &a.g.teams, Some(0));
    a.dirty = true;
    a.switch(Some(17));
    assert_eq!(a.g.manager, 17);
    assert_eq!(a.g.gap(17), 7);
    let pro = a.path.clone();
    a.g.teams[17].players[1].ban = 2;
    a.g.switch_competition();
    assert_eq!(a.g.teams[17].players[1].ban, 0);
    a.g.switch_competition();
    assert_eq!(a.g.teams[17].players[1].ban, 2);
    a.g.live.until(5400, &a.g.teams, Some(17));
    a.g.settle();
    a.g.next(None);
    assert!(!a.g.continental());
    assert_eq!(a.g.day, 1);
    assert_eq!(a.g.europe.as_ref().unwrap().results[0].len(), 18);
    a.switch(None);
    assert_eq!(a.g.live.time, 477);
    a.switch(Some(17));
    assert_eq!(a.g.day, 1);
    assert_eq!(a.g.progress.len(), 1);
    assert_eq!(a.g.teams[17].players[1].ban, 1);
    assert_eq!(a.g.progress[0].players.len(), 25);
    std::fs::remove_file(path.with_extension("settings.json")).unwrap();
    std::fs::remove_file(pro).unwrap();
    std::fs::remove_file(path).unwrap();
}

#[test]
fn travel_duration_and_personal_focus() {
    use crate::training::{Drill::*, Week};
    let g = Game::professional(1, 2);
    let run = |duration, travel| {
        let mut t = g.teams[g.manager].clone();
        t.plan_settings.duration = [duration; 2];
        t.players[5].dev.focus = Some(Strength);
        t.train(Week([Technique; 2]), &g.live.stats[g.side()], 4, travel);
        t.players[5].clone()
    };
    let light = run(0, false);
    let hard = run(2, false);
    let away = run(2, true);
    assert!(hard.profile.strength > light.profile.strength);
    assert_eq!(
        hard.profile.touch,
        g.teams[g.manager].players[5].profile.touch
    );
    assert!(away.fitness < hard.fitness && hard.fitness < light.fitness);
    assert_eq!(hard.dev.recent, [Some(Strength); 2]);
}
