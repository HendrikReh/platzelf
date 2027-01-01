//! Preferences are shared by all careers and stored separately from match saves.
use crate::{
    AppState,
    text::{Lang, dec},
};
use bevy::{
    prelude::*,
    window::{Monitor, MonitorSelection, PrimaryMonitor, WindowMode},
};
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Page {
    #[default]
    Play,
    Home,
    Settings,
    About,
    Season,
    Exit,
    NewGame,
    /// A look back at the career, and the way to end it.
    Farewell,
    Hall,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub sound: bool,
    pub volume: u8,
    pub crowd: bool,
    pub inches: u8,
    pub fullscreen: bool,
    pub slot: usize,
    /// Explanations during the first season.
    pub hints: bool,
    /// None follows macOS.
    pub language: Option<Lang>,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            sound: true,
            volume: 50,
            crowd: true,
            inches: 14,
            fullscreen: false,
            slot: 0,
            hints: true,
            language: None,
        }
    }
}
impl Preferences {
    pub fn read(base: &Path) -> Self {
        let mut p: Self = fs::read(base.with_extension("settings.json"))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        p.volume = p.volume.min(100);
        p.inches = p.inches.clamp(14, 38);
        p.slot = p.slot.min(crate::SLOTS - 1);
        p
    }
    pub fn save(self, base: &Path) -> std::io::Result<()> {
        let file = base.with_extension("settings.json");
        let tmp = file.with_extension("json.tmp");
        fs::create_dir_all(file.parent().unwrap())?;
        fs::write(&tmp, serde_json::to_vec_pretty(&self)?)?;
        fs::rename(tmp, file)
    }
    pub fn language(self) -> Lang {
        self.language.unwrap_or_else(Lang::system)
    }
    pub fn gain(self) -> f32 {
        if self.sound {
            (self.volume as f32 / 100.).powi(2)
        } else {
            0.
        }
    }
    pub fn size(self, available: Vec2) -> Vec2 {
        let t = (self.inches as f32 - 14.) / 24.;
        let target = Vec2::new(1280. + 1280. * t, 820. + 560. * t);
        let room = (available - Vec2::new(40., 105.)).max(Vec2::new(940., 630.));
        target.min(room)
    }
}
#[derive(Default)]
pub struct Desktop {
    pub page: Page,
    pub prefs: Preferences,
    pub notice: String,
    pub gpu: String,
    pub resolution: String,
    pub quit: bool,
    pub preview_sound: bool,
}
impl AppState {
    pub fn menu(&mut self, page: Page) {
        self.running = false;
        self.save();
        self.desktop.page = page;
    }
    pub fn remember(&mut self) {
        self.desktop.notice = match self.desktop.prefs.save(&self.base) {
            Ok(()) => String::new(),
            Err(e) => tr!("error.settings", e = e),
        }
    }
}
pub fn apply(
    mut a: ResMut<AppState>,
    mut window: Single<&mut Window>,
    displays: Query<(&Monitor, Option<&PrimaryMonitor>)>,
    adapter: Res<bevy::render::renderer::RenderAdapterInfo>,
    mut applied: Local<Option<(u8, bool)>>,
    mut close: MessageReader<bevy::window::WindowCloseRequested>,
    mut exit: MessageWriter<AppExit>,
) {
    if close.read().next().is_some() {
        a.menu(Page::Exit);
    }
    if a.desktop.quit {
        exit.write(AppExit::Success);
        return;
    }
    if a.desktop.gpu.is_empty() {
        a.desktop.gpu = format!("{} · {:?}", adapter.name, adapter.backend);
    }
    let pref = a.desktop.prefs;
    if *applied != Some((pref.inches, pref.fullscreen)) {
        let center = match window.position {
            bevy::window::WindowPosition::At(p) => Some(p + window.physical_size().as_ivec2() / 2),
            _ => None,
        };
        let Some((display, _)) = displays.iter().max_by_key(|(m, primary)| {
            if center.is_some_and(|p| {
                let q = p - m.physical_position;
                q.cmpge(IVec2::ZERO).all() && q.cmplt(m.physical_size().as_ivec2()).all()
            }) {
                2
            } else {
                u8::from(primary.is_some())
            }
        }) else {
            return;
        };
        if pref.fullscreen {
            window.mode = WindowMode::BorderlessFullscreen(MonitorSelection::Current);
        } else {
            window.mode = WindowMode::Windowed;
            let size = pref.size(display.physical_size().as_vec2() / display.scale_factor as f32);
            window.resolution.set(size.x, size.y);
            window.position = bevy::window::WindowPosition::Centered(MonitorSelection::Current);
        }
        *applied = Some((pref.inches, pref.fullscreen));
    }
    if matches!(a.desktop.page, Page::About | Page::Settings) {
        a.desktop.resolution = tr!(
            "menu.resolution",
            w = window.physical_width(),
            h = window.physical_height(),
            scale = dec(window.scale_factor(), 1)
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn screen_sizes_fit_retina_and_ultrawide_displays() {
        let mut p = Preferences::default();
        for screen in [
            Vec2::new(1512., 982.),
            Vec2::new(1920., 1080.),
            Vec2::new(3840., 1600.),
        ] {
            let mut last = Vec2::ZERO;
            for inches in 14..=38 {
                p.inches = inches;
                let size = p.size(screen);
                assert!(size.cmpge(last).all() && size.cmple(screen).all());
                assert!(size.x >= 940. && size.y >= 630.);
                last = size;
            }
        }
        p.sound = false;
        assert_eq!(p.gain(), 0.);
    }
}
