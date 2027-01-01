//! Locally generated effects. The audio clock runs independently of match speed.
use crate::{AppState, preferences::Page};
use bevy::{audio::Volume, prelude::*};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Component, PartialEq)]
pub enum Cue {
    Stand,
    Goal,
    Whistle,
}
#[derive(Resource)]
pub struct Sounds([Handle<AudioSource>; 3]);

fn generate(cue: Cue) -> AudioSource {
    const RATE: u32 = 22050;
    let frames = match cue {
        Cue::Stand => 8 * RATE,
        Cue::Goal => 2 * RATE,
        Cue::Whistle => RATE / 3,
    };
    let mut wav = Vec::with_capacity((44 + frames * 2) as usize);
    wav.extend(b"RIFF");
    wav.extend((36 + frames * 2).to_le_bytes());
    wav.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
    wav.extend(RATE.to_le_bytes());
    wav.extend((2 * RATE).to_le_bytes());
    wav.extend(b"\x02\0\x10\0data");
    wav.extend((frames * 2).to_le_bytes());
    let mut seed = 12345678_u32;
    let (mut low, mut mid, mut phase) = (0., 0., 0.);
    for i in 0..frames {
        let t = i as f32 / RATE as f32;
        let left = (frames - i) as f32 / RATE as f32;
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let noise = seed as f32 / u32::MAX as f32 * 2. - 1.;
        low += 0.038 * (noise - low);
        mid += 0.31 * (noise - mid);
        let crowd = (mid - low) * 0.46 + low * 1.45;
        let value = match cue {
            Cue::Stand => crowd * (0.24 + 0.048 * (t * 2.35).sin() + 0.035 * (t * 5.5).sin()),
            Cue::Goal => crowd * (1.15 + 0.1 * (t * 14.).sin()) * (left * 0.68).min(1.),
            Cue::Whistle => {
                phase += TAU * (2850. + 80. * (t * 90.).sin() - 250. * t) / RATE as f32;
                (phase.sin() * 0.22 + (phase * 1.042).sin() * 0.1 + noise * 0.024)
                    * (left * 8.).min(1.)
            }
        };
        let edge = (t.min(left) * 50.).min(1.);
        wav.extend((((value * edge).clamp(-1., 1.) * i16::MAX as f32) as i16).to_le_bytes());
    }
    AudioSource { bytes: wav.into() }
}
pub fn setup(mut commands: Commands, mut assets: ResMut<Assets<AudioSource>>) {
    let sounds = Sounds([Cue::Stand, Cue::Goal, Cue::Whistle].map(|c| assets.add(generate(c))));
    commands.spawn((
        AudioPlayer::new(sounds.0[0].clone()),
        PlaybackSettings::LOOP.with_volume(Volume::Linear(0.)),
        Cue::Stand,
    ));
    commands.insert_resource(sounds);
}
type Snapshot = (usize, usize, u32, [i32; 2], bool);
pub fn play(
    mut a: ResMut<AppState>,
    mut commands: Commands,
    sounds: Res<Sounds>,
    mut sinks: Query<(&Cue, &mut AudioSink)>,
    mut previous: Local<Option<Snapshot>>,
) {
    let preview = std::mem::take(&mut a.desktop.preview_sound);
    let prefs = a.desktop.prefs;
    let gain = prefs.gain();
    let live = &a.g.live;
    let playing = a.running && a.desktop.page == Page::Play;
    let volume = |cue: Cue| {
        Volume::Linear(if cue == Cue::Stand {
            if prefs.crowd && playing {
                gain * (0.25 + 0.75 * (live.crowd as f32 / 50000.).clamp(0., 1.).sqrt())
            } else {
                0.
            }
        } else {
            gain
        })
    };
    for (cue, mut sink) in &mut sinks {
        let v = volume(*cue);
        if sink.volume() != v {
            sink.set_volume(v);
        }
    }
    let now = (
        a.g.manager,
        a.g.year * 100 + a.g.slot_id(),
        live.time,
        live.score,
        playing,
    );
    let old = previous.replace(now);
    let cue = if preview {
        Some(Cue::Whistle)
    } else if let Some((team, round, time, score, running)) = old
        && (team, round) == (now.0, now.1)
        && time <= live.time
    {
        if time < live.time && matches!(live.time, 2700 | 5400)
            || playing && !running && matches!(time, 0 | 2700)
        {
            Some(Cue::Whistle)
        } else if playing && score != live.score {
            Some(Cue::Goal)
        } else {
            None
        }
    } else {
        None
    };
    if let Some(cue) = cue
        && gain > 0.
    {
        commands.spawn((
            AudioPlayer::new(sounds.0[cue as usize].clone()),
            PlaybackSettings::DESPAWN.with_volume(volume(cue)),
            cue,
        ));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::audio::Decodable;
    #[test]
    fn effects_decode_and_contain_signal() {
        for cue in [Cue::Stand, Cue::Goal, Cue::Whistle] {
            let src = generate(cue);
            let decoder = src.decoder();
            assert!(decoder.take(2205).any(|s| s != 0));
        }
    }
}
