//! Read-only screenshots for documentation and visual checks. Developers only.
use crate::{AppState, model::Game, text, training, ui};
use bevy::prelude::*;
use std::path::PathBuf;

/// Fill a game with the traces of a very long career.
pub fn long_career(g: &mut Game) {
    use crate::{
        chronicle::*,
        life::Alumnus,
        stories::{Helper, Post},
        world,
    };
    let first = g.year;
    let places = [
        3, 1, 6, 2, 1, 5, 2, 9, 4, 1, 7, 3, 2, 8, 5, 3, 1, 4, 2, 1, 1, 3, 1,
    ];
    let steps = [
        0, 0, 1, 1, 2, 3, 3, 4, 4, 4, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5,
    ];
    for (i, (place, division)) in places.into_iter().zip(steps).enumerate() {
        g.chronicle.push(world::Chapter {
            year: first + i,
            club: g.manager,
            division,
            place,
            points: 70 - place as i32 * 3,
            target: 4,
            champions: g.divisions.iter().map(|d| d[i % 12]).collect(),
            europe: Some(if i == 20 {
                g.manager
            } else {
                g.divisions[7][i % 9]
            }),
            cup: Some(if i % 7 == 5 {
                g.manager
            } else {
                g.divisions[5][i % 9]
            }),
            cup_round: None,
            scorer: Some((g.club().players[i % 15].full_name(), 9 + i as u16 % 17)),
            outcome: match place {
                1 => world::Outcome::Champion,
                2 if division < 5 => world::Outcome::Promoted,
                _ => world::Outcome::Stayed,
            },
        });
    }
    let year = first + places.len();
    let why = [
        Why::Final,
        Why::Upset,
        Why::Comeback,
        Why::Derby,
        Why::Late,
        Why::Feast,
    ];
    for i in 0..26 {
        let other = g.divisions[i % 6][i % 11];
        g.memory.greats.push(Great {
            year: first + i * 9 / 10,
            day: i,
            club: g.manager,
            ids: if i % 3 == 0 {
                [other, g.manager]
            } else {
                [g.manager, other]
            },
            score: [[4, 3], [0, 2], [5, 1], [3, 2]][i % 4],
            why: why[i % 6],
            stage: match i % 4 {
                0 => Stage::Cup(6),
                1 => Stage::Europe(16),
                k => Stage::League(k + 3),
            },
            crowd: 61_240 - i as i32 * 1_877,
            hero: (i % 2 == 0).then(|| (g.club().players[i % 15].full_name(), 3)),
            shootout: None,
        });
    }
    g.memory.streak = 11;
    for (i, mark) in MARKS.into_iter().enumerate() {
        g.memory.records.retain(|r| r.mark != mark);
        let named = !matches!(
            mark,
            Mark::Win | Mark::Loss | Mark::Streak | Mark::Crowd | Mark::Points
        );
        g.memory.records.push(Record {
            mark,
            value: [
                700,
                500,
                27,
                62_000,
                84,
                31,
                5,
                16,
                38,
                78_500_000,
                104_000_000,
            ][i],
            year: first + i * 2,
            club: g.manager,
            name: if named {
                g.club().players[i].full_name()
            } else {
                String::new()
            },
            other: Some(g.divisions[5][i]),
            score: if mark == Mark::Loss { [1, 6] } else { [8, 1] },
        });
    }
    let players = g.club().players.clone();
    for (i, p) in players.iter().enumerate() {
        g.alumni.push(Alumnus {
            id: if i % 3 == 0 {
                g.teams[g.divisions[4][i % 18]].players[3].id
            } else {
                900_000 + i as u32
            },
            name: p.full_name(),
            role: p.role,
            face: p.face,
            nation: p.nation,
            traits: p.traits.clone(),
            games: 312 - i as u32 * 11,
            goals: (i as u32 * 7) % 94,
            club: g.manager,
            since: first + i / 2,
            until: first + 6 + i / 2,
            retired: (i % 3 != 0).then_some(first + 9 + i / 2),
            homegrown: i % 4 == 0,
            coach: (i % 3 == 1).then(|| g.coaches[i].id),
            overseas: None,
        });
    }
    for (i, post) in [Post::Youth, Post::Coach, Post::Scout]
        .into_iter()
        .enumerate()
    {
        let p = &players[i * 4 + 2];
        let at = g.manager;
        g.teams[at].helpers.push(Helper {
            id: 910_000 + i as u32,
            name: p.full_name(),
            face: p.face,
            nation: p.nation,
            post,
            since: year - 3,
            wage: 900,
        });
    }
    g.fame = 88.;
    g.year = year;
}
pub fn prepare(app: &mut App, output: PathBuf) {
    if std::env::args().any(|arg| arg == "--english") {
        text::set(text::Lang::En);
    } else if std::env::args().any(|arg| arg == "--german") {
        text::set(text::Lang::De);
    }
    use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk};
    app.world_mut().resource_mut::<AppState>().locked = true;
    if std::env::args().any(|arg| arg == "--large") {
        let mut windows = app.world_mut().query::<&mut Window>();
        for mut window in windows.iter_mut(app.world_mut()) {
            window.resolution.set_scale_factor_override(Some(2.));
        }
    }
    // Look at a page of the career that has been loaded.
    if let Some(mode) = std::env::args().find_map(|s| s.strip_prefix("--show=").map(String::from)) {
        let mut state = app.world_mut().resource_mut::<AppState>();
        state.screen.preview(&mode);
        state.desktop.page = match mode.as_str() {
            "farewell" => crate::preferences::Page::Farewell,
            _ => crate::preferences::Page::Play,
        };
    }
    if std::env::args().any(|arg| arg == "--preview-profiles") {
        let mut state = app.world_mut().resource_mut::<AppState>();
        state.screen.page = ui::tab::SQUAD;
        state.screen.squad_tab = 1;
    } else if std::env::args().any(|arg| arg == "--preview-training") {
        let mut state = app.world_mut().resource_mut::<AppState>();
        let mut game = Game::new();
        for day in 0..5 {
            if day > 0 {
                game.planned = training::recommend(&game.reports).map(|advice| advice.plan);
                game.next();
            }
            game.live.until(5400, &game.teams, Some(game.manager));
            game.settle();
        }
        state.screen = ui::Screen::new(&game);
        state.screen.page = ui::tab::TRAINING;
        state.g = game;
    } else if std::env::args().any(|arg| arg == "--preview-tactics") {
        let mut state = app.world_mut().resource_mut::<AppState>();
        let mut game = Game::new();
        game.live.until(2700, &game.teams, Some(0));
        game.teams[0].shape = 1;
        game.teams[0].plan = 2;
        game.teams[0].press = 2;
        game.live.until(5400, &game.teams, Some(0));
        game.settle();
        state.screen = ui::Screen::new(&game);
        state.screen.show_comparison();
        state.screen.page = ui::tab::MATCH;
        state.g = game;
    }
    if let Some(mode) =
        std::env::args().find_map(|s| s.strip_prefix("--pro-preview=").map(String::from))
    {
        let mut state = app.world_mut().resource_mut::<AppState>();
        let village = [
            "season",
            "start",
            "village",
            "market",
            "person",
            "years",
            "history",
            "new",
            "contracts",
            "board",
            "sacked",
            "rivals",
            "cup",
            "grounds",
            "story",
        ];
        let mut game = if village.contains(&mode.as_str()) {
            Game::new()
        } else {
            Game::professional(0, 0)
        };
        let count = match mode.as_str() {
            "season" => 22,
            "cup" => 9,
            "years" | "history" | "rivals" => 22 * 4 + 6,
            "sacked" => 10,
            "board" | "village" | "week" | "person" | "contracts" | "scorers" | "table"
            | "club" => 8,
            "trend" | "growth" => 5,
            "campus" => 12,
            "story" => 4,
            "events" | "load" | "groups" | "europe" | "exit" => 2,
            _ => 0,
        };
        for i in 0..count {
            if i > 0 {
                game.next();
            }
            if let Some(offers) = game.dismissed.clone() {
                game.take_over(offers[0]);
            }
            if i < count - 1 {
                game.delegate_cards();
            }
            if i == count - 1 && ["village", "week", "years", "story"].contains(&mode.as_str()) {
                break;
            }
            game.live.until(5400, &game.teams, Some(game.manager));
            game.settle();
        }
        if mode == "campus" {
            use crate::grounds::{Facility, Site};
            let helpers = {
                let mut later = game.clone();
                long_career(&mut later);
                later.club().helpers[..2].to_vec()
            };
            let t = &mut game.teams[game.manager];
            t.grounds.levels = [3, 3, 2, 3, 1];
            t.helpers = helpers;
            t.grounds.site = Some(Site {
                what: Facility::Training,
                weeks: 6,
            });
        }
        if mode == "story" {
            use crate::{stories, week};
            let players = &game.club().players;
            let (player, other) = (players[7].id, players[10].id);
            let facts = stories::Facts {
                name: players[7].full_name(),
                other: players[10].full_name(),
                club: 0,
                rival: game.neighbour(),
                sum: 640,
            };
            game.cards = ["dog", "prank", "roof"]
                .into_iter()
                .filter_map(|id| stories::scene(id, player, other, facts.sum))
                .map(|scene| week::Card::new(week::Topic::Story(scene)))
                .collect();
            game.decide(1, 2);
            game.decide(2, 0);
        }
        if [
            "records", "greats", "people", "seasons", "farewell", "hall", "finale",
        ]
        .contains(&mode.as_str())
        {
            long_career(&mut game);
            game.start.challenge = crate::legacy::Challenge::Faithful;
        }
        if mode == "sacked" {
            game.dismissed = Some(vec![12, 4, 7]);
        }
        state.screen = ui::Screen::new(&game);
        state.screen.preview(&mode);
        state.fresh = mode == "start";
        use crate::preferences::Page;
        state.desktop.page = match mode.as_str() {
            "start" => Page::Home,
            "farewell" => Page::Farewell,
            "hall" => Page::Hall,
            "about" => Page::About,
            "settings" => Page::Settings,
            "exit" => Page::Exit,
            "season" => Page::Season,
            "new" => Page::NewGame,
            _ => Page::Play,
        };
        state.g = game;
        if mode == "finale" || mode == "hall" {
            state.retire();
        }
        if mode == "hall" {
            for (i, clubs) in [vec![12, 30, 52], vec![3], vec![45, 71]]
                .into_iter()
                .enumerate()
            {
                let mut plaque = state.hall[0].clone();
                plaque.clubs = clubs;
                plaque.score = [1_310, 420, 145][i];
                plaque.to -= 3 * (i + 1);
                plaque.titles = 5 - i;
                plaque.cups = 2 - i;
                plaque.europe = 0;
                state.hall.push(plaque);
            }
        }
    }
    app.add_systems(
        Update,
        move |mut commands: Commands,
              mut count: Local<u32>,
              gpu: Res<bevy::render::renderer::RenderAdapterInfo>,
              state: Res<AppState>| {
            if !state.ready {
                return;
            }
            *count += 1;
            if *count == 6 {
                println!("Rendering via {} / {:?}", gpu.name, gpu.backend);
                // The preview is read-only. Complete the synchronous capture even
                // when macOS has suspended redraws for an obscured window.
                let mut save = save_to_disk(PathBuf::from(&output));
                commands.spawn(Screenshot::primary_window()).observe(
                    move |event: On<ScreenshotCaptured>| {
                        save(event);
                        std::process::exit(0);
                    },
                );
            }
        },
    );
}
