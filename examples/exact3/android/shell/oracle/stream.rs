// Compare the exact input module, including claim order, at the Rust boundary.
#![allow(unused)]
mod ash {
    include!(concat!(env!("ASH_ABI"), "/witness.rs"));
}
fn edge(bits: u32, selector: u64, default: f32) -> f32 {
    match selector % 43 {
        0 => 0.,
        1 => -0.,
        2 => f32::INFINITY,
        3 => f32::NEG_INFINITY,
        4 => f32::from_bits(0x7fc00001),
        5 => f32::from_bits(1),
        6 => f32::from_bits(bits),
        _ => default,
    }
}
macro_rules! drive {
    () => {
        pub fn step(q: &mut Inputs, i: u64, r: u64) -> (u8, usize, Vec<[u64; 8]>) {
            use Phase::*;
            let id = if r & 256 == 0 {
                ((r >> 12) % 36) as i32 - 2
            } else {
                ((r >> 12) % 4) as i32
            };
            let phase = match (r >> 3) % 10 {
                0 | 1 => Down,
                2 => Up,
                3 => Cancel,
                _ => Move,
            };
            let at_ns = if r & 0x4000 == 0 { i } else { r };
            let p = PointerSample {
                id,
                phase,
                at_ns,
                primary: r % 7 == 0,
                x_px: crate::edge((r >> 32) as u32, i, ((r >> 33) % 565) as f32),
                y_px: crate::edge(r as u32, i + 7, (r % 355) as f32 - 33.0),
                density: crate::edge((r >> 27) as u32, i + 14, 2.625),
            };
            let device = ((r >> 19) % 6) as i32;
            let mut data = Vec::new();
            let status = match r % 64 {
                0..=2 => q.focus(r & 512 != 0, at_ns, !at_ns) as u8 + 10,
                3..=5 => {
                    for input in q.claim().collect(&std::sync::atomic::AtomicUsize::new(0)) {
                        data.push(match input {
                            Input::Pointer(v) => [
                                0,
                                v.id as u64,
                                v.phase as u64,
                                v.at_ns,
                                v.primary as u64,
                                v.x_px.to_bits().into(),
                                v.y_px.to_bits().into(),
                                v.density.to_bits().into(),
                            ],
                            Input::PadButton(v) => [
                                1,
                                v.device as u64,
                                v.at_ns,
                                v.button as u64,
                                v.down as u64,
                                0,
                                0,
                                0,
                            ],
                            Input::PadRemoved { device, at_ns } => {
                                [2, device as u64, at_ns, 0, 0, 0, 0, 0]
                            }
                            Input::Cancel { at_ns } => [3, at_ns, 0, 0, 0, 0, 0, 0],
                            Input::Focus {
                                focused,
                                at_ns,
                                wall_ns,
                            } => [4, focused as u64, at_ns, wall_ns, 0, 0, 0, 0],
                            Input::PadAxis(v) => [
                                5,
                                v.device as u64,
                                v.at_ns,
                                v.axis as u64,
                                v.value.to_bits().into(),
                                0,
                                0,
                                0,
                            ],
                            Input::Key(v) => [
                                6,
                                v.device as u64,
                                v.at_ns,
                                v.phase as u64,
                                v.code as u64,
                                v.scan_code as u64,
                                v.repeat_count as u64,
                                0,
                            ],
                        });
                    }
                    12
                }
                6..=9 => q.post(Input::PadRemoved { device, at_ns }, false) as u8,
                10..=14 => q.post(
                    Input::PadButton(PadButtonSample {
                        device,
                        button: ((r >> 34) % 17) as u8,
                        down: r & 4096 != 0,
                        at_ns,
                    }),
                    false,
                ) as u8,
                15 => q.post(Input::Cancel { at_ns }, r & 16384 != 0) as u8,
                16 => q.post_cancel(&[p], at_ns, None) as u8,
                17..=20 => q.post_moves(
                    &[PointerSample {
                        phase: Move,
                        primary: false,
                        ..p
                    }],
                    None,
                ) as u8,
                21..=24 => q.post(
                    Input::PadAxis(PadAxisSample {
                        device,
                        axis: ((r >> 34) % 6) as u8,
                        value: crate::edge(r as u32, i + 11, 0.5),
                        at_ns,
                    }),
                    false,
                ) as u8,
                25..=28 => q.post(
                    Input::Key(KeySample {
                        device,
                        code: 12,
                        scan_code: 10,
                        phase,
                        at_ns,
                        repeat_count: (r % 3) as i32,
                    }),
                    false,
                ) as u8,
                _ => q.post(Input::Pointer(p), r & 65536 != 0) as u8,
            };
            (status, q.len(), data)
        }
    };
}
mod stock {
    include!(concat!(env!("RUST_TREE"), "/android/shell/src/input.rs"));
    drive!();
}
mod mixed {
    use crate::ash;
    include!(concat!(env!("ASH_SRC"), "/input.rs"));
    drive!();
}
fn main() {
    let mut x = stock::Inputs::default();
    let mut y = mixed::Inputs::default();
    let mut r = 0x9090_2600_09a3_85fdu64;
    let mut hist = [0; 13];
    for i in 0..1_000_000 {
        r ^= r << 13;
        r ^= r >> 7;
        r ^= r << 17;
        // Probe the independent public distance entry as well as queue ranking.
        let a = [edge(r as u32,i,4.), edge((r >> 32) as u32,i+1,-1.)];
        let b = [edge(r as u32,i+2,1.), edge((r >> 32) as u32,i+3,7.)];
        let c = [edge(r as u32,i+4,12.), edge((r >> 32) as u32,i+5,-28.)];
        assert_eq!(stock::strays_farther(a,b,c),mixed::strays_farther(a,b,c),"distance step={i} r={r}");
        let a = stock::step(&mut x, i, r);
        let b = mixed::step(&mut y, i, r);
        assert_eq!(a, b, "step={i} r={r}");
        hist[a.0 as usize] += 1;
    }
    println!("{hist:?}");
}
