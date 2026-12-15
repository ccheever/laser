use exact_game_session::{
    core::{InputEvent, InputKind, Player, Pointer, PointerPhase, Tick},
    Session,
};
use session_k::ffi;
use std::{hint::black_box, time::Instant};
mod held;
mod projected;
include!("contact.rs");
fn event(x: i32) -> InputEvent {
    InputEvent {
        at: Tick(0),
        player: Player(0),
        kind: InputKind::Pointer(Pointer {
            position: [x, 0],
            view_size: [64, 64],
            view: 1,
            phase: PointerPhase::Move,
            ray: None,
        }),
    }
}
fn cycle<const K: bool>() -> u64 {
    let mut v = Vec::with_capacity(2);
    let mut sum = 0;
    for i in 0..100000 {
        for x in [i, 50000 - i] {
            let e = black_box(event(x));
            if K {
                projected::hold(&mut v, e, Some([0, 0]), false)
            } else {
                held::hold(&mut v, e, Some([0, 0]), false)
            }
        }
        let (a, b) = if K {
            projected::take(&mut v, 0)
        } else {
            held::take(&mut v, 0)
        };
        sum +=
            black_box(a).kind.pointer_sample().unwrap().1.position[0] as u64 + b.is_some() as u64;
    }
    sum
}
fn pixels<const K: bool>(s: &Session) -> u64 {
    let mut sum = 0;
    for i in 0..100000 {
        let x = black_box((i % 5000) as f32 + 0.25);
        let m = black_box(1.5);
        sum += if K {
            ffi::gs_pixels(x, 400., m).unwrap()
        } else {
            s.pixels([x, 400.], m)
                .map_or(0, |[a, b]| a as u64 | ((b as u64) << 32))
        };
    }
    sum
}
fn main() {
    eprintln!("event bytes {}", std::mem::size_of::<InputEvent>());
    eprintln!(
        "small move buffers {} bytes",
        std::mem::size_of::<[u64; 32]>()
            + std::mem::size_of::<[u32; 17]>()
            + std::mem::size_of::<[Option<InputEvent>; 17]>()
    );
    let s = Session::new(1, 1);
    println!("work,round,stock_ns,k_ns,control_ns,checksum");
    for work in ["moves", "pixels"] {
        for round in 0..17 {
            let mut a = [(0, 0); 3];
            for j in 0..3 {
                let arm = (j + round) % 3;
                let t = Instant::now();
                let sum = match (work, arm) {
                    ("moves", 1) => cycle::<true>(),
                    ("moves", _) => cycle::<false>(),
                    (_, 1) => pixels::<true>(&s),
                    _ => pixels::<false>(&s),
                };
                a[arm] = (t.elapsed().as_nanos(), black_box(sum));
            }
            assert!(a.iter().all(|x| x.1 == a[0].1));
            if round >= 2 {
                println!(
                    "{work},{},{},{},{},{}",
                    round - 2,
                    a[0].0,
                    a[1].0,
                    a[2].0,
                    a[0].1
                );
            }
        }
    }
}
