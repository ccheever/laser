// The ABI is word based so no Rust enum layout crosses the boundary.
use crate::*;
use exact_game_core::math::{Quat, Vec3};
use exact_game_core::{CueKey, Curve, Entity, Phase, Tick, Track};
pub(crate) fn pack(e: Entity) -> u64 {
    (e.index as u64) << 32 | e.generation as u64
}
pub(crate) fn entity(x: u64) -> Entity {
    Entity {
        index: (x >> 32) as u32,
        generation: x as u32,
    }
}
pub(crate) fn bits(x: f32) -> u64 {
    x.to_bits() as u64
}
pub(crate) fn f(x: u64) -> f32 {
    f32::from_bits(x as u32)
}
pub(crate) fn vec3(w: &[u64]) -> Vec3 {
    Vec3::new(f(w[0]), f(w[1]), f(w[2]))
}
pub(crate) fn point(w: &mut [u64], v: Option<Vec3>) {
    if let Some(p) = v {
        w[..4].copy_from_slice(&[1, bits(p.x), bits(p.y), bits(p.z)])
    }
}
pub(crate) fn track_row(t: Track<f32>) -> [u64; 6] {
    [
        bits(t.value),
        bits(t.target),
        t.start.0,
        t.ticks as _,
        t.curve as _,
        t.phase.bits() as _,
    ]
}
pub(crate) fn as_track(w: &[u64]) -> Track<f32> {
    Track {
        value: f(w[0]),
        target: f(w[1]),
        start: Tick(w[2]),
        ticks: w[3] as _,
        curve: [
            Curve::Linear,
            Curve::EaseIn,
            Curve::EaseOut,
            Curve::EaseInOut,
            Curve::Step,
        ][w[4] as usize],
        phase: Phase::from_bits(w[5] as _),
    }
}
pub(crate) fn voice_key(w: &[u64]) -> VoiceKey {
    if w[0] == 0 {
        VoiceKey::Entity(entity(w[1]))
    } else {
        VoiceKey::Instance(w[1])
    }
}
pub(crate) fn cue(w: &[u64]) -> CueKey {
    CueKey {
        tick: Tick(w[1]),
        kind: w[2],
        source: (w[3] != 0).then(|| entity(w[4])),
        n: w[5] as _,
    }
}
pub(crate) fn key(w: &[u64]) -> SoundKey {
    if w[0] == 2 {
        SoundKey::OneShot(cue(w))
    } else {
        SoundKey::Voice(voice_key(w))
    }
}
pub(crate) fn row(c: &AudioCommand) -> [u64; 32] {
    let mut w = [0; 32];
    w[0] = c.at.0;
    w[1] = c.offset as _;
    match c.kind {
        AudioKind::Play { key, play } => {
            w[3..12].copy_from_slice(&[
                2,
                key.tick.0,
                key.kind,
                key.source.is_some() as _,
                key.source.map_or(0, pack),
                key.n as _,
                play.sound.0,
                play.bus.0,
                play.gain.0 as _,
            ]);
            w[17] = play.pitch.0 as _;
            point(&mut w[23..], play.place);
        }
        AudioKind::Start { key, .. }
        | AudioKind::Change { key, .. }
        | AudioKind::Stop { key, .. } => {
            (w[3], w[4]) = match key {
                VoiceKey::Entity(e) => (0, pack(e)),
                VoiceKey::Instance(x) => (1, x),
            };
            w[2] = 3;
            if let AudioKind::Start { voice, .. } | AudioKind::Change { voice, .. } = c.kind {
                w[2] = if matches!(c.kind, AudioKind::Start { .. }) {
                    1
                } else {
                    2
                };
                w[9] = voice.sound.0;
                w[10] = voice.bus.0;
                w[11..17].copy_from_slice(&track_row(voice.gain));
                w[17..23].copy_from_slice(&track_row(voice.pitch));
                point(&mut w[23..], voice.place);
            }
        }
        AudioKind::Rebuild => w[2] = 4,
        AudioKind::BusGain { bus, gain } => {
            w[2] = 5;
            w[10] = bus.0;
            w[11] = gain.0 as _;
        }
        AudioKind::Listener {
            position,
            rotation: q,
        } => {
            w[2] = 6;
            point(&mut w[23..], Some(position));
            w[27..31].copy_from_slice(&[bits(q.x), bits(q.y), bits(q.z), bits(q.w)]);
        }
        AudioKind::Silence => w[2] = 7,
        AudioKind::History => w[2] = 8,
    }
    w
}
pub(crate) fn command(w: &[u64]) -> AudioCommand {
    let sound = SoundId(w[9]);
    let bus = BusId(w[10]);
    let place = (w[23] != 0).then(|| vec3(&w[24..]));
    let kind = match w[2] {
        0 => AudioKind::Play {
            key: cue(&w[3..]),
            play: Play {
                sound,
                bus,
                place,
                gain: Gain(w[11] as _),
                pitch: Pitch(w[17] as _),
            },
        },
        1 | 2 => {
            let key = voice_key(&w[3..]);
            let voice = VoiceState {
                sound,
                bus,
                place,
                gain: as_track(&w[11..]),
                pitch: as_track(&w[17..]),
            };
            if w[2] == 1 {
                AudioKind::Start { key, voice }
            } else {
                AudioKind::Change { key, voice }
            }
        }
        3 => AudioKind::Stop {
            key: voice_key(&w[3..]),
        },
        4 => AudioKind::Rebuild,
        5 => AudioKind::BusGain {
            bus,
            gain: Gain(w[11] as _),
        },
        6 => AudioKind::Listener {
            position: vec3(&w[24..]),
            rotation: Quat {
                x: f(w[27]),
                y: f(w[28]),
                z: f(w[29]),
                w: f(w[30]),
            },
        },
        7 => AudioKind::Silence,
        8 => AudioKind::History,
        _ => unreachable!(),
    };
    AudioCommand {
        at: Tick(w[0]),
        offset: w[1] as _,
        kind,
    }
}
