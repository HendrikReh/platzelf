#[macro_use]
mod text;

mod analysis;
mod board;
#[cfg(test)]
mod calibration;
mod chronicle;
mod club;
mod cup;
mod europe;
mod grounds;
mod legacy;
mod life;
#[cfg(test)]
mod longrun;
mod market;
mod model;
mod movement;
mod pitch;
mod preferences;
mod preview;
mod profile;
mod restarts;
mod rivals;
mod sound;
mod stories;
#[cfg(test)]
mod tests;
mod training;
mod ui;
mod week;
mod workload;
mod world;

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
    faces: Handle<Image>,
    /// Every picture on the screen has been loaded.
    ready: bool,
    path: PathBuf,
    base: PathBuf,
    error: String,
    locked: bool,
    /// No career has been started in this slot yet.
    fresh: bool,
    /// Finished careers of this player.
    hall: Vec<legacy::Plaque>,
    dirty: bool,
    elapsed: f32,
}
/// Independent careers a player can keep side by side.
const SLOTS: usize = 3;
impl AppState {
    fn new(path: PathBuf) -> Self {
        let loaded = match fs::read(&path) {
            Ok(bytes) => serde_json::from_slice::<Game>(&bytes)
                .map(Some)
                .map_err(|e| e.to_string()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.to_string()),
        };
        let fresh = matches!(loaded, Ok(None));
        let (g, error) = match loaded {
            Ok(g) => (g.unwrap_or_else(Game::new), String::new()),
            Err(e) => (Game::new(), tr!("error.save_protected", e = e)),
        };
        let mut state = Self::with(g, path);
        state.fresh = fresh;
        state.locked = !error.is_empty();
        state.error = error;
        state
    }
    fn with(g: Game, path: PathBuf) -> Self {
        Self {
            desktop: default(),
            screen: ui::Screen::new(&g),
            old: g.live.pos,
            old_ball: g.live.ball,
            g,
            fresh: false,
            hall: vec![],
            locked: false,
            error: String::new(),
            base: path.clone(),
            path,
            fraction: 0.,
            running: false,
            faces: default(),
            ready: false,
            dirty: false,
            elapsed: 0.,
        }
    }
    fn slot_path(&self, slot: usize) -> PathBuf {
        if slot == 0 {
            return self.base.clone();
        }
        let name = self.base.file_stem().unwrap_or_default().to_string_lossy();
        self.base
            .with_file_name(format!("{name}-{}.json", slot + 1))
    }
    fn slot(&self) -> usize {
        (0..SLOTS)
            .find(|&i| self.slot_path(i) == self.path)
            .unwrap_or(0)
    }
    /// Open another career. An empty slot leads to the page for a new one.
    fn switch(&mut self, slot: usize) {
        use preferences::Page;
        if slot != self.slot() {
            self.save();
            if self.dirty && !self.locked {
                return;
            }
            let next = Self::new(self.slot_path(slot));
            if next.locked {
                self.error = next.error.clone();
                return;
            }
            self.adopt(next, slot);
        }
        self.screen.page = ui::tab::WEEK;
        self.desktop.page = if self.fresh {
            Page::NewGame
        } else {
            Page::Play
        };
    }
    /// Start a new career in the current slot.
    fn begin(&mut self, start: world::Start) {
        let slot = self.slot();
        self.adopt(Self::with(Game::create(start), self.path.clone()), slot);
        self.dirty = true;
        self.desktop.page = preferences::Page::Play;
        self.save();
    }
    /// End the career and add it to the hall of fame.
    fn retire(&mut self) {
        if self.g.ended.is_some() {
            return;
        }
        self.running = false;
        self.hall.push(self.g.retire());
        self.hall.sort_by_key(|p| std::cmp::Reverse(p.score));
        if !self.locked
            && let Err(e) = legacy::write(&self.base, &self.hall)
        {
            self.error = tr!("error.save_failed", e = e);
        }
        self.dirty = true;
        self.save();
    }
    fn adopt(&mut self, mut next: Self, slot: usize) {
        next.hall = std::mem::take(&mut self.hall);
        next.faces = self.faces.clone();
        next.base = self.base.clone();
        next.desktop = std::mem::take(&mut self.desktop);
        next.desktop.prefs.slot = slot;
        // The replaced career is saved already.
        self.dirty = false;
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
            Err(e) => self.error = tr!("error.save_failed", e = e),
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
                    .any(|e| e.note.dismissal());
                // An injured player of ours needs a replacement.
                let hurt = !self.g.club().delegate
                    && self
                        .g
                        .live
                        .log
                        .iter()
                        .rev()
                        .take_while(|e| e.second == end)
                        .any(|e| e.note == pitch::Note::Injury && e.side == self.g.side());
                if end == 2700 || end == 5400 || sending_off || hurt {
                    if hurt {
                        self.screen.panel = 0;
                    } else if sending_off {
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
        if self.elapsed > 30. || !self.running {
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
    app.faces = server.load("portraits.png");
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
/// A picture that changes with the game. The old one stays until the new one is ready.
#[derive(Default)]
struct Picture {
    shown: Option<(String, Handle<Image>, bevy_egui::egui::TextureId)>,
    next: Option<(String, Handle<Image>)>,
}
impl Picture {
    fn show(&mut self, path: String, contexts: &mut EguiContexts, server: &AssetServer) {
        let current = self.shown.as_ref().is_some_and(|s| s.0 == path);
        if !current && self.next.as_ref().is_none_or(|n| n.0 != path) {
            self.next = Some((path.clone(), server.load(path)));
        }
        let ready = self
            .next
            .as_ref()
            .is_some_and(|(_, image)| self.shown.is_none() || server.is_loaded(image));
        if ready && let Some((path, image)) = self.next.take() {
            if let Some((_, old, _)) = self.shown.take() {
                contexts.remove_image(&old);
            }
            let id = contexts.add_image(EguiTextureHandle::Strong(image.clone()));
            self.shown = Some((path, image, id));
        }
    }
    fn ready(&self, server: &AssetServer) -> bool {
        self.next.is_none() && self.shown.as_ref().is_none_or(|s| server.is_loaded(&s.1))
    }
    fn id(&self) -> bevy_egui::egui::TextureId {
        self.shown.as_ref().map_or_else(default, |s| s.2)
    }
}
#[derive(Default)]
struct Pictures {
    faces: Option<bevy_egui::egui::TextureId>,
    ground: Picture,
    view: Picture,
    parts: Picture,
}
fn draw(
    mut contexts: EguiContexts,
    mut app: ResMut<AppState>,
    server: Res<AssetServer>,
    mut pictures: Local<Pictures>,
) -> Result {
    let p = &mut *pictures;
    let faces = *p
        .faces
        .get_or_insert_with(|| contexts.add_image(EguiTextureHandle::Strong(app.faces.clone())));
    let (stage, light) = app.g.scenery();
    let file = format!("stadium/{stage}-{}.jpg", light.file());
    p.ground.show(file, &mut contexts, &server);
    if app.screen.on_grounds() {
        let weather = app.g.weather();
        let view = format!("grounds/{}.jpg", weather.file());
        p.view.show(view, &mut contexts, &server);
        let parts = if weather == grounds::Light::Snow {
            "grounds/parts-snow.png"
        } else {
            "grounds/parts.png"
        };
        p.parts.show(parts.into(), &mut contexts, &server);
    }
    app.ready = server.is_loaded(&app.faces)
        && [&p.ground, &p.view, &p.parts]
            .iter()
            .all(|i| i.ready(&server));
    let art = ui::Art {
        ground: p.ground.id(),
        faces,
        view: p.view.id(),
        parts: p.parts.id(),
    };
    ui::render(contexts.ctx_mut()?, &mut app, art);
    Ok(())
}
fn main() {
    let path = std::env::var_os("PLATZELF_SAVE")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
                .join("Library/Application Support/Platzelf/career.json")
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
    text::set(text::Lang::system());
    let mut state = AppState::new(path);
    if std::env::var_os("PLATZELF_PREVIEW").is_none() {
        state.desktop.prefs = preferences::Preferences::read(&state.base);
        text::set(state.desktop.prefs.language());
        state.hall = legacy::read(&state.base);
        let slot = state.desktop.prefs.slot;
        if state.slot_path(slot).is_file() {
            state.switch(slot);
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
                        title: tr!("app.name").into(),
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
        preview::prepare(&mut app, output.into());
    }
    app.run();
}
