use exact_game_core::*;
use exact_game_core::data::{DecodeError, encode};
use std::fmt::Write;

#[derive(Clone, Copy, Data)]
struct Wind(u32);
#[derive(Clone, Copy, Data)]
struct Stable(bool);
components! { saved: [Wind, Stable] }

struct Sample;
impl Game for Sample {
    type Args = ();
    fn registration() -> Registration { Registration::new().list(list()) }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}

pub fn observe() -> String {
    let mut sim = Sim::new::<Sample>((), 23, Identity::default()).unwrap();
    let mut out = String::new();
    let mut seed = 4567_u32;
    sim.edit(|world| {
        for turn in 0..2 {
            let mut s = world.staging(267).unwrap();
            let mut ordinals = vec![0, 1, 63, 64, 65, 127, 128, 191, 192, 255, 256, 266];
            for _ in 0..32 {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                ordinals.push(seed % 267);
            }
            if turn == 1 { ordinals.reverse(); }
            for k in ordinals {
                for (column, id, valid) in [
                    (0, Wind::ID, encode(&Wind(k))),
                    (1, Stable::ID, encode(&Stable(true))),
                ] {
                    for decode in [false, true, true, false] {
                        let bytes = if decode { valid.as_slice() } else { &[] };
                        let response = match s.stage(id, k, bytes) {
                            Ok(()) => "ok".to_owned(),
                            Err(Unstaged::Row(DecodeError::End { at: 0 })) => "end".to_owned(),
                            Err(Unstaged::Row(e @ DecodeError::Invalid { at: 0, what })) => {
                                format!("{what}|{e}")
                            }
                            other => panic!("{other:?}"),
                        };
                        writeln!(out, "{turn} {column} {k} {} {response}", u8::from(decode)).unwrap();
                    }
                }
            }
            assert_eq!(s.world().len(), 0);
            if turn == 1 {
                let made = s.commit();
                for k in [0, 63, 64, 127, 128, 255, 256, 266] {
                    assert_eq!(world.require::<Wind>(made[k]).0, k as u32);
                    assert!(world.require::<Stable>(made[k]).0);
                }
            }
        }
    });
    out
}
