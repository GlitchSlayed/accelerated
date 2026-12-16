//! Short original cues generated as 22.05 kHz mono PCM at startup.
use crate::game::{Screen, Session};
use accelerated::sim::{Match, Rig};
use bevy::prelude::*;
use std::f32::consts::TAU;

#[derive(Resource)]
pub struct Voices(Vec<Handle<AudioSource>>);
#[derive(Default)]
pub struct Last {
    row: usize,
    screen: Screen,
    score: [u8; 2],
    holder: Option<usize>,
    hook: bool,
    swing: f32,
    beat: u8,
    guard: f32,
    burst: f32,
    broken: u32,
    wall: bool,
    ground: bool,
}
fn chirp(hz: f32, end: f32, seconds: f32, noise: f32) -> AudioSource {
    const RATE: u32 = 22050;
    let len = (seconds * RATE as f32) as u32;
    let mut bytes = Vec::<u8>::with_capacity(44 + len as usize * 2);
    bytes.extend(b"RIFF");
    bytes.extend((36 + len * 2).to_le_bytes());
    bytes.extend(b"WAVEfmt ");
    bytes.extend(16u32.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(RATE.to_le_bytes());
    bytes.extend((RATE * 2).to_le_bytes());
    bytes.extend(2u16.to_le_bytes());
    bytes.extend(16u16.to_le_bytes());
    bytes.extend(b"data");
    bytes.extend((len * 2).to_le_bytes());
    let mut seed = 19u32;
    for i in 0..len {
        let t = i as f32 / RATE as f32;
        let u = t / seconds;
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let grain = seed as f32 / u32::MAX as f32 - 0.5;
        let phase = TAU * t * (hz + 0.5 * (end - hz) * u);
        let wave = phase.sin() * 0.57 + (phase * 1.503).sin() * 0.195 + (phase * 2.).sin() * 0.085;
        let amp = (t * 330.).min(1.) * (1. - u).powi(3) * 0.37;
        let sample = (amp * (wave * (1. - noise) + grain * noise) * i16::MAX as f32) as i16;
        bytes.extend(sample.to_le_bytes());
    }
    AudioSource {
        bytes: bytes.into(),
    }
}
pub fn setup(mut c: Commands, mut audio: ResMut<Assets<AudioSource>>) {
    let voices = [
        (740., 1220., 0.093, 0.02),
        (330., 1100., 0.32, 0.06),
        (760., 110., 0.43, 0.17),
        (104., 24., 0.56, 0.21),
        (880., 211., 0.28, 0.36),
        (145., 65., 0.39, 0.86),
        (330., 889., 0.76, 0.03),
        (109., 367., 0.52, 0.31),
        (234., 48., 0.56, 0.91),
        (180., 245., 0.36, 0.65),
        (93., 41., 0.17, 0.76),
        (1290., 340., 0.078, 0.23),
        (615., 184., 0.098, 0.17),
        (981., 125., 0.33, 0.12),
        (106., 1894., 0.21, 0.12),
    ];
    c.insert_resource(Voices(
        voices
            .into_iter()
            .map(|(a, b, t, n)| audio.add(chirp(a, b, t, n)))
            .collect(),
    ));
}
pub fn update(
    mut c: Commands,
    s: Res<Session>,
    g: Res<Match>,
    voices: Res<Voices>,
    mut last: Local<Last>,
) {
    if s.capture.is_some() {
        return;
    }
    let r = g.runners[s.local];
    let current = Last {
        row: s.front.row,
        screen: s.screen,
        score: g.score,
        holder: g.ball.holder,
        hook: r.hook.is_some(),
        swing: r.swing,
        beat: r.rhythm.sequence,
        guard: r.shield,
        burst: r.dash_cd,
        broken: g.arena.broken,
        wall: r.wall_running,
        ground: r.grounded,
    };
    let next = if current.screen != last.screen {
        Some(1)
    } else if current.row != last.row {
        Some(0)
    } else if s.screen != Screen::Playing {
        None
    } else if current.score != last.score {
        Some(6)
    } else if current.holder != last.holder && current.holder == Some(s.local) {
        Some(1)
    } else if current.guard < last.guard - 0.03 {
        Some(7)
    } else if (r.rig == Rig::Pulse
        && current.swing > 0.
        && r.rhythm.wind == 0
        && current.beat != last.beat)
        || (r.rig != Rig::Pulse && current.swing > last.swing + 0.01)
    {
        Some(match r.rig {
            Rig::Pulse => 3,
            Rig::Shear => 4,
            Rig::Glint => 11,
            Rig::Chorus => 12,
            Rig::Aureole => 13,
            Rig::Nocturne => 14,
        })
    } else if current.hook && !last.hook {
        Some(2)
    } else if current.burst > last.burst {
        Some(5)
    } else if current.broken > last.broken {
        Some(8)
    } else if current.wall && !last.wall {
        Some(9)
    } else if current.ground && !last.ground {
        Some(10)
    } else {
        None
    };
    if !s.front.silent
        && let Some(i) = next
    {
        c.spawn((
            AudioPlayer::new(voices.0[i].clone()),
            PlaybackSettings::DESPAWN,
        ));
    }
    *last = current;
}
