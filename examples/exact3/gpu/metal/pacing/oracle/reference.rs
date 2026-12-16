mod oracle {
    use std::sync::{Condvar, Mutex, MutexGuard};
    include!("original.rs");
    include!("host.rs");
    #[cfg(limits)]
    include!("limits.rs");
    include!("dispatch.rs");
    include!("device.rs");
    #[cfg(generated)]
    include!("generated.rs");
    include!("lifecycle.rs");
    type Claim = ();
    include!("cell.rs");
    struct CAFrameRateRange {
        minimum: f32,
        maximum: f32,
        preferred: f32,
    }
    mod ffi {
        include!("loans.rs");
        pub struct SendDrawable(pub Option<Texture>);
        pub struct Texture(pub usize, pub usize);
        impl Texture {
            pub fn width(&self) -> usize {
                self.0
            }
            pub fn height(&self) -> usize {
                self.1
            }
        }
        pub fn native<T>(_: &str, f: impl FnOnce() -> T) -> Result<T, String> {
            Ok(f())
        }
        pub fn drawable_texture(t: &Option<Texture>) -> Option<&Texture> {
            t.as_ref()
        }
        pub fn host_time_ns() -> u64 {
            97
        }
    }
    fn loan(n: u64) -> Pending {
        Pending {
            drawable: None,
            update: DisplayUpdate { serial: n, arrived: 0.0, target: 0.0, target_presentation: 0.0, drawable_id: 0 },
        }
    }
    pub fn run() {
        #[cfg(generated)]
        if std::env::args().nth(1).as_deref() == Some("generated") {
            return generated();
        }
        cell_paths();
        lifecycle();
        dispatch::run();
        device_paths();
        let mut seed = 0x9e3779b9u32;
        for _ in 0..64 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            println!(
                "gm_pacing_latency(bits: {seed})=={}",
                validate_latency(f32::from_bits(seed)).is_ok()
            );
        }
        for (w, h) in [(0, 0), (32, 32), (16, 32), (256, 256), (u32::MAX, 1)] {
            for (width, height) in [
                (w as usize, h as usize),
                (32, 16),
                (16, 32),
                (0, 0),
                (1 << 32, 0),
                (32, (1 << 32) + 32),
            ] {
                for (drawable, texture) in [(false, false), (true, false), (true, true)] {
                    let mut p = loan(1);
                    p.drawable = drawable
                        .then(|| ffi::SendDrawable(texture.then_some(ffi::Texture(width, height))));
                    println!(
                        "gm_pacing_matches(drawable: {drawable}, texture: {texture}, width: {width}, height: {height}, w: {w}, h: {h})=={}",
                        p.matches([w, h]).unwrap()
                    );
                }
            }
        }
        for bits in [
            0, 1, 0x80000000, 0x3f000000, 0x3f7fffff, 0x3f800000, 0x3f800001, 0x3fc00000,
            0x40000000, 0x40000001, 0x40400000, 0x40800000, 0x41f00000, 0x42700000, 0x7f800000,
            0xff800000, 0x7fc00001,
        ] {
            let x = f32::from_bits(bits);
            println!(
                "gm_pacing_latency(bits: {bits})=={}",
                validate_latency(x).is_ok()
            );
            for present in [true, false] {
                let r = frame_rate(present.then_some(x));
                println!(
                    "gm_test_rate(present: {present}, bits: {bits}, a: {}, b: {}, c: {})",
                    r.minimum.to_bits(),
                    r.maximum.to_bits(),
                    r.preferred.to_bits()
                );
            }
        }
        for op in 0..6 {
            for mask in 0..if op == 1 { 32 } else { 16 } {
                let held = mask & 1 != 0;
                let paused = mask & 2 != 0;
                let stopping = mask & 4 != 0;
                let stale = mask & 8 != 0;
                let flag = match op {
                    1 => mask & 16 == 0,
                    2 => !held,
                    4 => !stale,
                    _ => false,
                };
                for idle in [0, 2, 3, 4] {
                    if op != 1 && idle != 2 {
                        continue;
                    }
                    let shared = if (op == 1 || op == 4) && !flag {
                        #[cfg(target_os = "macos")]
                        {
                            Shared::seeded(if op == 1 {
                                pacing_tests::PacingSeed::DeliverWhilePaused
                            } else {
                                pacing_tests::PacingSeed::ResumeKeepsGeneration
                            })
                        }
                        #[cfg(not(target_os = "macos"))]
                        {
                            continue;
                        }
                    } else {
                        Shared::default()
                    };
                    let arg = if op == 2 { 7 } else { 9 } + u64::from(stale);
                    {
                        let mut s = shared.slot();
                        s.pending = held.then(|| loan(3)).into();
                        s.paused = paused;
                        s.stopping = stopping;
                        s.awaiting_resize = true;
                        s.idle = idle;
                        s.generation = 9;
                        s.delivered = 7;
                        s.last_resumed_ns = 55;
                        s.last_update_ns = 52;
                        s.begun = 4;
                    }
                    let action = match op {
                        0 => {
                            assert_eq!(shared.begin_update(), 9);
                            0
                        }
                        1 => {
                            let pause = shared.deliver(None, loan(0).update, arg);
                            let published = shared.slot().delivered != 7;
                            u32::from(pause) + 2 * u32::from(published)
                        }
                        2 => {
                            shared.put_back(loan(arg), flag);
                            if shared
                                .slot()
                                .pending
                                .as_ref()
                                .is_some_and(|p| p.update.serial == arg)
                            {
                                4
                            } else {
                                0
                            }
                        }
                        3 => {
                            assert_eq!(shared.pause().is_some(), held);
                            5
                        }
                        4 => {
                            assert_eq!(shared.resume(97).is_some(), held);
                            5
                        }
                        _ => {
                            shared.retire(None).unwrap();
                            5
                        }
                    };
                    let s = shared.slot();
                    let expected = [
                        s.pending.as_ref().map_or(0, |p| p.update.serial),
                        s.awaiting_resize as u64,
                        s.idle.into(),
                        s.paused as u64,
                        s.delivered,
                        s.last_update_ns,
                        s.last_resumed_ns,
                        s.generation,
                        s.begun,
                    ];
                    print!(
                        "gm_test_slot(op: {op}, arg: {arg}, held: {held}, paused: {paused}, stopping: {stopping}, flag: {flag}, idle: {idle}, action: {action}"
                    );
                    for (j, w) in expected.iter().enumerate() {
                        print!(", v{j}: {w}");
                    }
                    println!(")");
                }
            }
        }
    }
}
use oracle::pacing_tests;
#[cfg(limits)]
fn main() { oracle::limits() }
#[cfg(not(limits))]
fn main() {
    oracle::run()
}
