//! Rebuild the website's example with cargo run --release --example pages_replay.
#![allow(dead_code)]
#[macro_use]
#[path = "../src/text.rs"]
mod text;
#[path = "../src/analysis.rs"]
mod analysis;
#[path = "../src/board.rs"]
mod board;
#[path = "../src/chronicle.rs"]
mod chronicle;
#[path = "../src/club.rs"]
mod club;
#[path = "../src/cup.rs"]
mod cup;
#[path = "../src/europe.rs"]
mod europe;
#[path = "../src/grounds.rs"]
mod grounds;
#[path = "../src/legacy.rs"]
mod legacy;
#[path = "../src/life.rs"]
mod life;
#[path = "../src/market.rs"]
mod market;
#[path = "../src/model.rs"]
mod model;
#[path = "../src/movement.rs"]
mod movement;
#[path = "../src/pitch.rs"]
mod pitch;
#[path = "../src/profile.rs"]
mod profile;
#[path = "../src/restarts.rs"]
mod restarts;
#[path = "../src/rivals.rs"]
mod rivals;
#[path = "../src/stories.rs"]
mod stories;
#[path = "../src/training.rs"]
mod training;
#[path = "../src/week.rs"]
mod week;
#[path = "../src/workload.rs"]
mod workload;
#[path = "../src/world.rs"]
mod world;

/// Length of the excerpt in seconds.
const LENGTH: usize = 33;

struct Moment {
    owner: usize,
    ball: pitch::Point,
    players: [[pitch::Point; 11]; 2],
    score: [i32; 2],
}
fn distance(a: pitch::Point, b: pitch::Point) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
/// One passage of play without goals, restarts or substitutions in between.
fn continuous(part: &[Moment]) -> bool {
    part.windows(2).all(|w| {
        w[0].score == w[1].score
            && distance(w[0].ball, w[1].ball) < 32.
            && (0..2)
                .all(|s| (0..11).all(|i| distance(w[0].players[s][i], w[1].players[s][i]) < 9.5))
    })
}
fn main() {
    // The page tells of a team that is a goal down. Find such a match at home.
    let found = (0..200).any(|seed| {
        excerpt(model::Game::create(world::Start {
            seed,
            club: 0,
            level: world::Difficulty::Normal,
            challenge: Default::default(),
        }))
    });
    assert!(found, "no match fits the story of the page");
}
fn excerpt(mut game: model::Game) -> bool {
    if game.side() != 0 {
        return false;
    }
    let club = game.manager;
    let m = &mut game.live;
    m.until(2700, &game.teams, Some(club));
    game.teams[club].shape = 1;
    game.teams[club].plan = 2;
    game.teams[club].press = 2;
    let first = 2701;
    let mut moments = vec![];
    let line = m.line;
    for second in first..5300 {
        m.until(second, &game.teams, Some(club));
        if m.line != line {
            break;
        }
        moments.push(Moment {
            owner: m.owner,
            ball: m.ball,
            players: m.pos,
            score: m.score,
        });
    }
    // The liveliest passage is the one in which the ball travels furthest.
    let Some(start) = (0..moments.len().saturating_sub(LENGTH))
        .filter(|&i| {
            let score = moments[i].score;
            score[0] + 1 == score[1] && continuous(&moments[i..i + LENGTH])
        })
        .max_by(|&a, &b| {
            let way = |i: usize| {
                moments[i..i + LENGTH]
                    .windows(2)
                    .map(|w| distance(w[0].ball, w[1].ball))
                    .sum::<f32>()
            };
            way(a).total_cmp(&way(b))
        })
    else {
        return false;
    };
    let part = &moments[start..start + LENGTH];
    // Sampled once a second in decimetres.
    let pair = |p: pitch::Point| p.map(|v| (v * 10.).round() as i32);
    let frames: Vec<_> = part
        .iter()
        .map(|f| serde_json::json!([f.owner, pair(f.ball), f.players.map(|line| line.map(pair))]))
        .collect();
    let shirts: Vec<Vec<_>> = (0..2)
        .map(|s| {
            let team = &game.teams[m.ids[s]];
            line[s].iter().map(|&p| team.players[p].shirt).collect()
        })
        .collect();
    println!("start {} score {:?}", first + start as u32, part[0].score);
    let data = serde_json::json!({
        "start": first + start as u32,
        "clubs": m.ids.map(europe::name),
        "score": part[0].score,
        "shirts": shirts,
        "frames": frames,
    });
    std::fs::write("docs/web/replay.json", format!("{data}\n")).unwrap();
    true
}
