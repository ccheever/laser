mod k {
    include!("abi/windows.rs");
}
use std::hint::black_box;
use std::time::Instant;

fn main() {
    let mut buf = vec![0; 4096];
    let mut rust = String::with_capacity(buf.len());
    let inputs: Vec<_> = (0..8)
        .map(|i| swift_hooks::SwiftHooks {
            scroll_edge: i & 1 != 0,
            refresh: i & 2 != 0,
            motion: i & 4 != 0,
        })
        .collect();
    for h in &inputs {
        rust.clear();
        motion::emit_effect_hooks(&mut rust, h);
        let n = k::at_emit_effect_hooks(h.scroll_edge, h.refresh, h.motion, &mut buf).unwrap();
        assert_eq!(rust.as_bytes(), &buf[..n as usize]);
    }
    println!("storage {} {}", rust.capacity(), buf.capacity());
    for round in 0..10 {
        let mut pair = [0; 3];
        for arm in [round % 2, 1 - round % 2, 2] {
            let start = Instant::now();
            for _ in 0..4096 {
                for h in black_box(&inputs) {
                    if arm != 1 {
                        rust.clear();
                        motion::emit_effect_hooks(&mut rust, h);
                        black_box(rust.as_bytes());
                    } else {
                        let n =
                            k::at_emit_effect_hooks(h.scroll_edge, h.refresh, h.motion, &mut buf)
                                .unwrap();
                        black_box(&buf[..n as usize]);
                    }
                }
            }
            pair[arm] = start.elapsed().as_nanos();
        }
        if round > 0 {
            println!("{} {} {}", pair[0], pair[1], pair[2]);
        }
    }
}
