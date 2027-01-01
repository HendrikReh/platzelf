//! Opens every screen in both languages and checks that no text collides.
use super::*;
use crate::{
    board::{Station, Trouble, Ultimatum},
    legacy::{CHALLENGES, Quest},
    preferences::Page,
    text::{Lang, set},
};
use std::cell::RefCell;

type Label = (Rect, Option<Rect>, String);
thread_local!(pub static TEXTS: RefCell<Vec<Label>> = const { RefCell::new(Vec::new()) });

fn state(g: Game) -> AppState {
    let path = std::env::temp_dir().join("platzelf-layout-test/none.json");
    let mut a = AppState::new(path);
    a.locked = true;
    a.screen = Screen::new(&g);
    a.g = g;
    a
}
fn problems(a: &mut AppState, ctx: &Context, name: &str) -> Vec<String> {
    let raw = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1160., 774.))),
        ..Default::default()
    };
    for _ in 0..2 {
        TEXTS.take();
        let _ = ctx.run(raw.clone(), |ctx| {
            render(
                ctx,
                a,
                Art {
                    ground: TextureId::User(0),
                    faces: TextureId::User(1),
                    view: TextureId::User(2),
                    parts: TextureId::User(3),
                },
            )
        });
    }
    let list = TEXTS.take();
    assert!(!list.is_empty());
    let screen = Rect::from_min_size(Pos2::ZERO, vec2(1160., 774.));
    let mut found = vec![];
    // Names on the pitch may cross. Everything around it has to stay readable.
    let pitch = |r: &Rect| {
        a.desktop.page == Page::Home && r.min.x > 470.
            || a.desktop.page == Page::Play
                && a.screen.page == tab::MATCH
                && r.max.x < 815.
                && (174.0..692.).contains(&r.center().y)
    };
    for (i, (area, limit, text)) in list.iter().enumerate() {
        if !screen.contains_rect(*area) {
            found.push(format!("{name}: leaves the window: {text}"));
        }
        if let Some(limit) = limit
            && (area.width() > limit.width() - 4. || area.height() > limit.height())
        {
            found.push(format!(
                "{name}: {text} needs {:.0} of {:.0}",
                area.width() + 4.,
                limit.width()
            ));
        }
        if pitch(area) {
            continue;
        }
        for (other, _, second) in &list[i + 1..] {
            // Font boxes include room for accents, so only real contact counts.
            let shrink = |r: &Rect| r.shrink2(vec2(0., r.height() * 0.17));
            if shrink(area).intersects(shrink(other)) && !pitch(other) {
                found.push(format!("{name}: {text} | {second}"));
            }
        }
    }
    found
}

/// Every kind of question the week can ask.
fn topics(g: &Game) -> Vec<crate::week::Topic> {
    use crate::week::Topic;
    let player = g.club().players[7].id;
    let mut list = vec![
        Topic::Target,
        Topic::Ultimatum,
        Topic::Debt,
        Topic::Job { club: 45 },
        Topic::Unhappy { player },
        Topic::Contract {
            player,
            wage: 120_000,
            years: 3,
        },
        Topic::Approach {
            player,
            club: 45,
            fee: 0,
        },
        Topic::Approach {
            player,
            club: 45,
            fee: 12_500_000,
        },
    ];
    if let Some(c) = g.candidates.first() {
        list.push(Topic::Tip {
            player: c.player.id,
        });
    }
    list
}
#[test]
fn every_screen_fits_in_both_languages() {
    let mut fresh = Game::new();
    fresh.live.until(1300, &fresh.teams, Some(0));
    let play = |mut g: Game, days: usize| {
        for day in 0..days {
            if day > 0 {
                g.next();
            }
            g.live.until(2700, &g.teams, Some(g.manager));
            let t = &mut g.teams[g.manager];
            t.press = (t.press + 1) % 3;
            g.live.until(5400, &g.teams, Some(g.manager));
            g.settle();
        }
        g
    };
    let mut later = Game::new();
    for _ in 0..2 {
        while !later.last_day() {
            later.live.until(5400, &later.teams, Some(later.manager));
            later.settle();
            later.next();
        }
        later.live.until(5400, &later.teams, Some(later.manager));
        later.settle();
        later.next();
    }
    let games = [
        ("new", Game::new()),
        ("running", fresh),
        ("played", play(Game::new(), 6)),
        ("season", play(Game::new(), 22)),
        ("pro", play(Game::professional(0, 0), 5)),
        ("later", later),
    ];
    let mut found = vec![];
    for (label, g) in games {
        for lang in [Lang::De, Lang::En] {
            set(lang);
            let ctx = Context::default();
            let mut a = state(g.clone());
            let mut check = |a: &mut AppState, what: String| {
                found.extend(problems(a, &ctx, &format!("{label} {lang:?} {what}")))
            };
            for page in [
                Page::Home,
                Page::Settings,
                Page::About,
                Page::Season,
                Page::Exit,
            ] {
                a.desktop.page = page;
                check(&mut a, format!("{page:?}"));
            }
            a.desktop.page = Page::Play;
            for panel in 0..4 {
                a.screen = Screen::new(&a.g);
                a.screen.page = tab::MATCH;
                a.screen.panel = panel;
                check(&mut a, format!("match {panel}"));
            }
            a.screen.comparison = true;
            check(&mut a, "comparison".into());
            a.screen.comparison = false;
            for layer in 1..7 {
                a.screen.layer = layer;
                check(&mut a, format!("layer {layer}"));
            }
            a.screen = Screen::new(&a.g);
            a.screen.page = tab::MATCH;
            a.screen.stat_tab = 1;
            a.screen.panel = 1;
            check(&mut a, "restarts".into());
            for player in [3, 13] {
                a.screen = Screen::new(&a.g);
                a.screen.page = tab::MATCH;
                a.screen.selected = Some((a.g.side(), player));
                check(&mut a, format!("player {player}"));
                a.screen.page = tab::SQUAD;
                check(&mut a, format!("squad {player}"));
            }
            for i in 0..a.g.club().players.len() {
                a.screen = Screen::new(&a.g);
                a.screen.page = tab::SQUAD;
                a.screen.squad_tab = 1;
                a.screen.detail = 3;
                a.screen.roster = a.g.side();
                a.screen.selected = Some((a.g.side(), i));
                check(&mut a, format!("person {i}"));
            }
            for detail in 0..3 {
                a.screen = Screen::new(&a.g);
                a.screen.page = tab::SQUAD;
                a.screen.squad_tab = 1;
                a.screen.detail = detail;
                for attribute in detail * 15..detail * 15 + 15 {
                    if detail < 2 {
                        a.screen.attribute = attribute;
                    }
                    check(&mut a, format!("profile {detail}.{attribute}"));
                }
            }
            for div in 0..a.g.divisions.len() {
                for tab in 0..2 {
                    a.screen = Screen::new(&a.g);
                    a.screen.page = tab::LEAGUE;
                    a.screen.european = false;
                    a.screen.scope = usize::from(div > 5);
                    a.screen.div = div;
                    a.screen.tab = tab;
                    check(&mut a, format!("league {div} {tab}"));
                }
            }
            a.screen.european = true;
            check(&mut a, "europe".into());
            a.screen.european = false;
            a.screen.cup = true;
            for round in 0..a.g.cup.pairs.len() {
                a.screen.cup_round = round;
                check(&mut a, format!("cup {round}"));
            }
            a.screen.cup = false;
            for tab in 0..5 {
                a.screen.page = tab::CLUB;
                a.screen.club_tab = tab;
                check(&mut a, format!("club {tab}"));
            }
            for book in 0..4 {
                a.screen.book = book;
                check(&mut a, format!("chronicle {book}"));
            }
            if label == "pro" {
                let mut b = state(a.g.clone());
                crate::preview::long_career(&mut b.g);
                b.screen.page = tab::CLUB;
                b.screen.club_tab = 1;
                check(&mut b, "helpers".into());
                b.screen.page = tab::CLUB;
                b.screen.club_tab = 4;
                for book in 0..4 {
                    b.screen.book = book;
                    for page in 0..3 {
                        b.screen.book_page = page;
                        check(&mut b, format!("long chronicle {book} {page}"));
                    }
                }
                for quest in [Quest::Open, Quest::Failed(2040), Quest::Done(2041)] {
                    for challenge in CHALLENGES {
                        b.g.start.challenge = challenge;
                        b.g.quest = quest;
                        b.desktop.page = Page::Farewell;
                        check(&mut b, format!("farewell {challenge:?} {quest:?}"));
                    }
                }
                b.screen.parting = true;
                check(&mut b, "parting".into());
                b.desktop.page = Page::Hall;
                check(&mut b, "empty hall".into());
                for _ in 0..7 {
                    b.g.ended = None;
                    b.retire();
                }
                for page in [Page::Farewell, Page::Hall] {
                    b.desktop.page = page;
                    check(&mut b, format!("ended {page:?}"));
                }
                b.desktop.page = Page::Play;
                for page in [tab::WEEK, tab::MATCH, tab::SQUAD, tab::CAREER] {
                    b.screen.page = page;
                    check(&mut b, format!("ended {page}"));
                }
            }
            a.screen.book = 0;
            // Every mood of the board, every kind of money trouble.
            a.screen.club_tab = 0;
            let board = a.g.board.clone();
            for (trust, trouble) in [
                (5., Trouble::Warned),
                (25., Trouble::Banned),
                (50., Trouble::Deducted),
                (70., Trouble::None),
                (95., Trouble::None),
            ] {
                a.g.board.trust = trust;
                a.g.board.trouble = trouble;
                a.g.board.agreed = !a.g.board.agreed;
                check(&mut a, format!("board {trust}"));
                a.screen.page = tab::WEEK;
                check(&mut a, format!("week {trust}"));
                a.screen.page = tab::CLUB;
            }
            a.g.board.ultimatum = Some(Ultimatum {
                need: 10,
                won: 0,
                left: 5,
            });
            check(&mut a, "ultimatum".into());
            a.g.board = board;
            let stations = a.g.stations.clone();
            for (i, club) in [12, 45, 60, 88, 3, 27, 71].into_iter().enumerate() {
                a.g.stations.push(Station {
                    club,
                    since: 2030 + i,
                    until: Some(2031 + i),
                    sacked: i % 2 == 0,
                });
            }
            check(&mut a, "stations".into());
            a.g.stations = stations;
            // Everything a coach can remember.
            let coaches = a.g.coaches.clone();
            for (k, score) in [[4, 0], [2, 1], [1, 1], [0, 2], [0, 5]]
                .into_iter()
                .enumerate()
            {
                for c in &mut a.g.coaches {
                    c.rival = c.id % 40 == 0 || c.rival;
                    c.style = crate::rivals::STYLES[k];
                    c.heat = 100.;
                    c.taken = u8::from(k == 1) * 2;
                    c.duels = [12, 10, 14];
                    c.last = Some(crate::rivals::Duel {
                        year: 2031,
                        score,
                        club: 0,
                    });
                }
                a.screen.page = tab::WEEK;
                check(&mut a, format!("coach {k}"));
                a.screen.page = tab::CLUB;
                a.screen.club_tab = 3;
                check(&mut a, format!("rivals {k}"));
            }
            a.g.coaches = coaches;
            for read in [0., 0.3, 0.9] {
                a.g.live.read = [read; 2];
                a.screen.page = tab::MATCH;
                a.screen.panel = 0;
                check(&mut a, format!("read {read}"));
            }
            a.screen.page = tab::WEEK;
            a.g.dismissed = Some(vec![12, 45, 88]);
            check(&mut a, "sacked".into());
            a.g.dismissed = None;
            for tab in 0..4 {
                a.screen = Screen::new(&a.g);
                a.screen.page = tab::TRAINING;
                a.screen.training_tab = tab;
                for special in [false, true] {
                    a.screen.extra = [special; 2];
                    check(&mut a, format!("training {tab} {special}"));
                }
            }
            a.screen.page = tab::CAREER;
            check(&mut a, "career".into());
            a.screen.page = tab::WEEK;
            check(&mut a, "week".into());
            a.desktop.prefs.hints = true;
            while let Some(hint) = a.g.hint() {
                check(&mut a, format!("{hint:?}"));
                a.g.hints.push(hint);
            }
            check(&mut a, "week without hints".into());
            for topic in topics(&a.g) {
                a.g.cards = vec![
                    crate::week::Card {
                        topic,
                        outcome: None
                    };
                    3
                ];
                check(&mut a, format!("{topic:?}"));
                for choice in 0..3 {
                    let mut b = state(a.g.clone());
                    b.g.decide(0, choice);
                    b.screen.page = tab::WEEK;
                    check(&mut b, format!("{topic:?} {choice}"));
                }
            }
            if ["new", "pro"].contains(&label) {
                use crate::week::{Card, Outcome, Topic};
                let mut names: Vec<(usize, u32, String)> =
                    a.g.club()
                        .players
                        .iter()
                        .map(|p| (p.full_name().len(), p.id, p.full_name()))
                        .collect();
                names.sort();
                let (_, player, name) = names.pop().unwrap();
                let (_, other, second) = names.pop().unwrap();
                let facts = crate::stories::Facts {
                    name,
                    other: second,
                    club: 0,
                    rival: 45,
                    sum: if label == "pro" { 1_250_000 } else { 1_250 },
                };
                a.screen.page = tab::WEEK;
                for (scene, endings) in crate::stories::rehearse(player, other, &facts) {
                    let topic = Topic::Story(scene);
                    a.g.cards = vec![Card::new(topic); 3];
                    check(&mut a, format!("{scene:?}"));
                    for end in endings {
                        a.g.cards[0].outcome = Some(Outcome::Story(end));
                        check(&mut a, format!("{scene:?} end"));
                    }
                }
            }
            a.g.cards.clear();
            for i in 0..=a.g.candidates.len() {
                a.screen = Screen::new(&a.g);
                a.screen.page = tab::SQUAD;
                a.screen.squad_tab = 2;
                a.screen.candidate = a.g.candidates.get(i).map(|c| c.player.id);
                check(&mut a, format!("candidate {i}"));
            }
            if !a.g.candidates.is_empty() {
                let wants = a.g.candidates[0].wants;
                a.g.candidates[0].counter = Some(wants);
                a.screen.candidate = Some(a.g.candidates[0].player.id);
                check(&mut a, "counter".into());
            }
            a.screen.market_tab = 1;
            check(&mut a, "contracts".into());
            a.g.candidates.clear();
            a.screen.market_tab = 0;
            check(&mut a, "no candidates".into());
            a.desktop.page = Page::NewGame;
            for division in 0..11 {
                a.screen.draft.show(division);
                check(&mut a, format!("new career {division}"));
            }
            a.screen.draft.show(0);
            for challenge in 0..CHALLENGES.len() {
                a.screen.draft.pick(challenge);
                check(&mut a, format!("challenge {challenge}"));
            }
        }
    }
    found.sort();
    found.dedup();
    assert!(found.is_empty(), "{}", found.join("\n"));
}
