// Compile the exact adapter separately beside the unmodified crate.
use data::{DecodeError, Reader, Shape, Writer};
use exact_game_core::{self as stock, data, Data};
use std::{hint::black_box, time::Instant};
include!("adapter.rs");

fn verify() {
    let mut seed = 0xdab58b1b7u64;
    let mut rejected = [0usize; 2];
    let mut cases = 0;
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let mut bytes = [0; 24];
        for (j, chunk) in bytes.chunks_mut(8).enumerate() {
            chunk.copy_from_slice(&seed.rotate_left(13 * j as u32).to_le_bytes());
        }
        let offset = (seed % 8) as usize;
        let size = ((seed >> 16) % 17) as usize;
        let input = &bytes[..offset + size];
        macro_rules! compare {
            ($ty:ident, $width:ty, $slot:expr) => {{
                let mut a = Reader::new(input);
                let mut b = Reader::new(input);
                a.take(offset).unwrap();
                b.take(offset).unwrap();
                let expected = stock::$ty::decode(&mut a).map(|x| x.0);
                let got = $ty::decode(&mut b).map(|x| x.0);
                assert_eq!(
                    (&expected, a.position()),
                    (&got, b.position()),
                    "{} {i} {offset} {input:?}",
                    stringify!($ty)
                );
                if let Err(error) = got {
                    assert_eq!(error.to_string(), expected.unwrap_err().to_string());
                    rejected[$slot] += 1;
                }
                let word = seed as $width;
                let other = seed.rotate_left(32) as $width;
                assert_eq!(
                    data::encode(&$ty(word)),
                    data::encode(&stock::$ty(word)),
                    "{i} {word}"
                );
                assert_eq!(
                    $ty(word).cmp(&$ty(other)),
                    stock::$ty(word).cmp(&stock::$ty(other))
                );
            }};
        }
        compare!(Tick, u64, 0);
        compare!(Player, u8, 1);
        cases += 1;
    }
    assert!(Tick::shape() == stock::Tick::shape());
    assert!(Player::shape() == stock::Player::shape());
    assert_eq!(Tick::default().0, stock::Tick::default().0);
    assert_eq!(Player::default().0, stock::Player::default().0);
    println!("{cases} {} {}", rejected[0], rejected[1]);
}

fn sample(k: bool, n: u64) {
    let mut w = Writer::new();
    let mut total = 0u64;
    for round in 0..2 {
        let start = Instant::now();
        for i in 0..n {
            let x = black_box(i.wrapping_mul(0x9e3779b97f4a7c15));
            w.clear();
            if k {
                Tick(x).encode(&mut w);
            } else {
                stock::Tick(x).encode(&mut w);
            }
            let mut r = Reader::new(black_box(w.as_bytes()));
            let y = if k {
                Tick::decode(&mut r).unwrap().0
            } else {
                stock::Tick::decode(&mut r).unwrap().0
            };
            assert_eq!(y, x);
            total = total.wrapping_add(y);
        }
        if round == 1 {
            println!("{} {total}", start.elapsed().as_nanos());
        }
    }
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("rust") => sample(false, 500_000),
        Some("k") => sample(true, 500_000),
        _ => verify(),
    }
}
