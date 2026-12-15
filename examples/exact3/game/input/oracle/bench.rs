//! Already joined pad. Both loops consume and check every output.
mod k {
    include!(concat!(env!("W"), "/abi/input.rs"));
}
use exact_game_core::{InputKind, Player, Tick};
use exact_game_input::{Bindings, ConnectionId, Device, GamepadAxis, Hub, RawEvent};
use std::time::Instant;
const TABLE: &str = "p0 axis x GamepadLeftX dead_zone=0.2 scale=2";
const N: u64 = 250_000;
fn input(i: u64) -> f32 {
    ((i.wrapping_mul(7919) % 65536) as i32 - 32768) as f32 / 32768.
}
fn fold(hash: u64, i: u64, x: u32, y: u32) -> u64 {
    hash.rotate_left(9) ^ i ^ (x as u64) ^ ((y as u64) << 32)
}
fn main() {
    let mut hash = 0;
    let mut count = 0;
    let start;
    if std::env::args().nth(1).unwrap() == "rust" {
        let mut hub = Hub::new(Bindings::parse(TABLE).unwrap());
        hub.join(
            ConnectionId(1),
            Device::gamepad("pad"),
            Some(Player(0)),
            Tick(0),
        )
        .unwrap();
        let mut out = Vec::with_capacity(1);
        start = Instant::now();
        for i in 0..N {
            out.clear();
            hub.raw_into(
                ConnectionId(1),
                RawEvent::GamepadAxis {
                    axis: GamepadAxis::LeftX,
                    value: input(i),
                },
                Tick(i),
                &mut out,
            );
            if out.is_empty() {
                continue;
            }
            assert_eq!(out.len(), 1);
            assert_eq!(out[0].at, Tick(i));
            assert_eq!(out[0].player, Player(0));
            let InputKind::Axis(name, [x, y]) = &out[0].kind else {
                panic!()
            };
            assert_eq!(name, "x");
            hash = fold(hash, i, x.to_bits(), y.to_bits());
            count += 1;
        }
    } else {
        let mut w = vec![0; 512];
        assert_eq!(k::gi_parse(&mut w, TABLE.as_bytes(), 0).unwrap(), 0);
        assert_eq!(k::gi_index(&mut w).unwrap(), 0);
        assert_eq!(k::gi_join(&mut w, 1, 0, 0, 1, b"pad").unwrap(), 0);
        start = Instant::now();
        for i in 0..N {
            k::gi_clear_events(&mut w).unwrap();
            assert_eq!(
                k::gi_raw(&mut w, 1, i, 2, 0, input(i).to_bits(), b"", &[]).unwrap(),
                0
            );
            if w[16] == 0 {
                continue;
            }
            assert_eq!(w[16], 1);
            let e = &w[w[9] as usize..w[10] as usize];
            assert_eq!(&e[..4], &[i as u32, 0, 0, 3]);
            assert_eq!(&e[6..], &[1, 120]);
            hash = fold(hash, i, e[4], e[5]);
            count += 1;
        }
    }
    println!("{} {count} {hash:016x}", start.elapsed().as_nanos());
}
