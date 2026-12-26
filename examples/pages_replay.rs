//! Rebuild the website's example with cargo run --release --example pages_replay.
#![allow(dead_code)]
#[path = "../src/analysis.rs"]
mod analysis;
#[path = "../src/europe.rs"]
mod europe;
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
#[path = "../src/training.rs"]
mod training;
#[path = "../src/workload.rs"]
mod workload;

fn main() {
    let mut game = model::Game::new();
    let m = &mut game.live;
    m.until(2700, &game.teams, Some(0));
    game.teams[0].shape = 1;
    game.teams[0].plan = 2;
    game.teams[0].press = 2;
    // Keep a single continuous passage of play, sampled in decimetres.
    let pair = |p: pitch::Point| p.map(|v| (v * 10.).round() as i32);
    let mut frames = Vec::new();
    for second in 2926..=2958 {
        m.until(second, &game.teams, Some(0));
        assert_eq!(m.score, [0, 1]);
        assert!(m.line.iter().flatten().all(|&id| id != 99));
        frames.push(serde_json::json!([
            m.owner,
            pair(m.ball),
            m.pos.map(|line| line.map(pair))
        ]));
    }
    let data = serde_json::json!({"start":2926,"shirts":m.line.map(|line|line.map(|id|id+1)),"frames":frames});
    std::fs::write("docs/web/replay.json", format!("{data}\n")).unwrap();
}
