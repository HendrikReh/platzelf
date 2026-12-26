mod analysis;
#[cfg(test)]
mod calibration;
mod europe;
mod model;
mod movement;
mod pitch;
mod preferences;
mod profile;
mod restarts;
mod sound;
#[cfg(test)]
mod tests;
mod training;
mod ui;
mod workload;

use bevy::{
    prelude::*,
    window::{WindowResizeConstraints, WindowResolution},
    winit::{UpdateMode, WinitSettings},
};
use bevy_egui::{EguiContexts, EguiPlugin, EguiPrimaryContextPass, EguiTextureHandle};
use model::Game;
use pitch::Point;
use std::{fs, path::PathBuf, time::Duration};

#[derive(Resource)]
struct AppState {
    g: Game,
    desktop: preferences::Desktop,
    screen: ui::Screen,
    running: bool,
    fraction: f32,
    old: [[Point; 11]; 2],
    old_ball: Point,
    ground: Handle<Image>,
    path: PathBuf,
    base: PathBuf,
    error: String,
    locked: bool,
    dirty: bool,
    elapsed: f32,
}
impl AppState {
    fn new(path: PathBuf) -> Self {
        let loaded = match fs::read(&path) {
            Ok(bytes) => serde_json::from_slice::<Game>(&bytes).map_err(|e| e.to_string()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Game::new()),
            Err(e) => Err(e.to_string()),
        };
        let (mut g, error) = match loaded {
            Ok(g) => (g, String::new()),
            Err(e) => (Game::new(), format!("Spielstand geschützt · {}", e)),
        };
        // A pre-upgrade save may already have settled this round and applied training.
        g.init_profiles();
        g.add_report();
        Self {
            desktop: default(),
            screen: ui::Screen::new(&g),
            old: g.live.pos,
            old_ball: g.live.ball,
            g,
            locked: !error.is_empty(),
            error,
            base: path.clone(),
            path,
            fraction: 0.,
            running: false,
            ground: default(),
            dirty: false,
            elapsed: 0.,
        }
    }
    fn career_path(&self, choice: Option<usize>) -> PathBuf {
        choice.map_or_else(
            || self.base.clone(),
            |i| self.base.with_extension(format!("pro-{i}.json")),
        )
    }
    fn switch(&mut self, choice: Option<usize>) {
        let path = self.career_path(choice);
        if path == self.path {
            self.screen.page = 0;
            return;
        }
        self.save();
        if self.dirty || self.locked {
            return;
        }
        let mut next = Self::new(path);
        if next.locked {
            self.error = next.error.clone();
            return;
        }
        if let Some(id) = choice
            && next.g.europe.is_none()
        {
            if next.path.exists() {
                self.error = "Unerwarteter Spielstand · Datei geschützt".into();
                return;
            }
            next.g = Game::professional(id / 18, id % 18);
            next.screen = ui::Screen::new(&next.g);
            next.old = next.g.live.pos;
            next.old_ball = next.g.live.ball;
            next.dirty = true;
        }
        next.ground = self.ground.clone();
        next.base = self.base.clone();
        next.desktop = std::mem::take(&mut self.desktop);
        next.desktop.prefs.career = choice;
        next.remember();
        *self = next;
    }
    fn save(&mut self) {
        if self.locked || !self.dirty {
            return;
        }
        let write = || -> std::io::Result<()> {
            fs::create_dir_all(self.path.parent().unwrap())?;
            let tmp = self.path.with_extension("tmp");
            fs::write(&tmp, serde_json::to_vec(&self.g)?)?;
            fs::rename(tmp, &self.path)
        };
        match write() {
            Ok(()) => {
                self.error.clear();
                self.dirty = false;
            }
            Err(e) => self.error = format!("Speicherfehler · {}", e),
        }
        self.elapsed = 0.;
    }
    fn tick(&mut self, dt: f32) {
        self.elapsed += dt;
        if self.running {
            self.fraction += dt * (1 << self.g.speed) as f32;
            while self.fraction >= 1. {
                self.fraction -= 1.;
                self.old = self.g.live.pos;
                self.old_ball = self.g.live.ball;
                let end = self.g.live.time + 1;
                self.g.live.until(end, &self.g.teams, Some(self.g.manager));
                self.dirty = true;
                let sending_off = self
                    .g
                    .live
                    .log
                    .iter()
                    .rev()
                    .take_while(|e| e.second == end)
                    .any(|e| matches!(e.label.as_str(), "Rot" | "Gelb-Rot"));
                if end == 2700 || end == 5400 || sending_off {
                    if sending_off {
                        self.screen.panel = 2;
                    }
                    self.running = false;
                    self.fraction = 0.;
                    if end == 5400 {
                        self.g.settle();
                        self.screen.panel = 1;
                    }
                    break;
                }
            }
        }
        if self.elapsed > 8. || !self.running {
            self.save();
        }
    }
}
impl Drop for AppState {
    fn drop(&mut self) {
        self.save()
    }
}
fn setup(mut commands: Commands, server: Res<AssetServer>, mut app: ResMut<AppState>) {
    commands.spawn(Camera2d);
    app.ground = server.load("ground.png");
}
fn update(mut app: ResMut<AppState>, time: Res<Time<Real>>, mut settings: ResMut<WinitSettings>) {
    app.tick(time.delta_secs().min(0.1));
    settings.focused_mode = if app.running {
        UpdateMode::Continuous
    } else {
        UpdateMode::reactive(Duration::from_millis(250))
    };
    settings.unfocused_mode =
        UpdateMode::reactive_low_power(Duration::from_millis(if app.running { 95 } else { 1000 }));
}
fn draw(
    mut contexts: EguiContexts,
    mut app: ResMut<AppState>,
    mut tex: Local<Option<bevy_egui::egui::TextureId>>,
) -> Result {
    let id = *tex
        .get_or_insert_with(|| contexts.add_image(EguiTextureHandle::Strong(app.ground.clone())));
    ui::render(contexts.ctx_mut()?, &mut app, id);
    Ok(())
}
fn main() {
    let path = std::env::var_os("PLATZELF_SAVE")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
                .join("Library/Application Support/Platzelf/karriere.json")
        });
    let resources = std::env::current_exe()
        .unwrap()
        .parent()
        .unwrap()
        .join("../Resources/assets");
    let assets = if resources.is_dir() {
        resources.to_string_lossy().into_owned()
    } else {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .to_string_lossy()
            .into_owned()
    };
    let mut app = App::new();
    let mut state = AppState::new(path);
    if std::env::var_os("PLATZELF_PREVIEW").is_none() {
        state.desktop.prefs = preferences::Preferences::read(&state.base);
        if let Some(id) = state.desktop.prefs.career
            && state.career_path(Some(id)).is_file()
        {
            state.switch(Some(id));
        }
        state.desktop.page = preferences::Page::Home;
    }
    app.insert_resource(state)
        .add_plugins(
            DefaultPlugins
                .set(AssetPlugin {
                    file_path: assets,
                    ..default()
                })
                .set(WindowPlugin {
                    close_when_requested: false,
                    primary_window: Some(Window {
                        title: "Platzelf".into(),
                        resolution: WindowResolution::new(1280, 820),
                        resize_constraints: WindowResizeConstraints {
                            min_width: 940.,
                            min_height: 630.,
                            ..default()
                        },
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_plugins(EguiPlugin::default())
        .add_systems(Startup, (setup, sound::setup))
        .add_systems(Update, (update, preferences::apply, sound::play).chain())
        .add_systems(EguiPrimaryContextPass, draw);
    if let Some(output) = std::env::var_os("PLATZELF_PREVIEW") {
        use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk};
        app.world_mut().resource_mut::<AppState>().locked = true;
        if std::env::args().any(|arg| arg == "--preview-profiles") {
            let mut state = app.world_mut().resource_mut::<AppState>();
            state.screen.page = 1;
            state.screen.profiles = true;
        } else if std::env::args().any(|arg| arg == "--preview-training") {
            let mut state = app.world_mut().resource_mut::<AppState>();
            let mut game = Game::new();
            for day in 0..5 {
                if day > 0 {
                    game.planned = training::recommend(&game.reports).map(|advice| advice.plan);
                    game.next(None);
                }
                game.live.until(5400, &game.teams, Some(game.manager));
                game.settle();
            }
            state.screen = ui::Screen::new(&game);
            state.screen.page = 4;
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
            state.g = game;
        }
        if let Some(mode) =
            std::env::args().find_map(|s| s.strip_prefix("--pro-preview=").map(String::from))
        {
            let mut state = app.world_mut().resource_mut::<AppState>();
            let mut game = if mode == "season" || mode == "start" {
                Game::new()
            } else {
                Game::professional(0, 0)
            };
            let count = match mode.as_str() {
                "season" => 22,
                "trend" | "growth" => 5,
                "events" | "load" | "groups" | "europe" | "exit" => 2,
                _ => 0,
            };
            for i in 0..count {
                if i > 0 {
                    game.next(None);
                }
                game.live.until(5400, &game.teams, Some(game.manager));
                game.settle();
            }
            state.screen = ui::Screen::new(&game);
            state.screen.preview(&mode);
            use preferences::Page;
            state.desktop.page = match mode.as_str() {
                "start" => Page::Home,
                "about" => Page::About,
                "settings" => Page::Settings,
                "exit" => Page::Exit,
                "season" => Page::Season,
                _ => Page::Play,
            };
            state.g = game;
        }
        app.add_systems(
            Update,
            move |mut commands: Commands,
                  mut count: Local<u32>,
                  gpu: Res<bevy::render::renderer::RenderAdapterInfo>,
                  server: Res<AssetServer>,
                  state: Res<AppState>| {
                if !server.is_loaded(&state.ground) {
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
    app.run();
}
