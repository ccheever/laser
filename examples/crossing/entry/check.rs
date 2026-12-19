//! @ref LLP 0049.019.001#revision — linked execution vs Pilot and Rust.
use laser_pilot::{ExecOutcome, PilotState, Val};
#[cfg(not(order))]
use std::hint::black_box;

#[cfg(order)]
mod order;
mod original {
    include!(concat!(env!("OUT_DIR"), "/one/deposit.rs"));
}
mod other {
    include!(concat!(env!("OUT_DIR"), "/two/deposit.rs"));
}
mod mixed {
    include!(concat!(env!("OUT_DIR"), "/three/mix.rs"));
}
use original::{LaserMutSlice as Mut, LaserSlice as View};
include!(concat!(env!("OUT_DIR"), "/expected.rs"));

std::arch::global_asm!(
    "
.text
.p2align 2
_dirty_deposit:
    movk x1, #65535, lsl #32
    movk x2, #51966, lsl #48
    b _laser_deposit
_dirty_mix:
    movk x0, #65535, lsl #32
    movk x2, #51966, lsl #48
    movk x4, #65535, lsl #32
    b _laser_mix
"
);

unsafe extern "C" {
    fn dirty_deposit(d: Mut<u32>, b: u32, out: *mut u32) -> u32;
    fn dirty_mix(b: u32, s: View<u32>, d: Mut<u32>, out: *mut u32) -> u32;
    fn rust_deposit(d: Mut<u32>, b: u32, out: *mut u32) -> u32;
    fn rust_mix(b: u32, s: View<u32>, d: Mut<u32>, out: *mut u32) -> u32;
}

fn live(addr: *const (), words: &[u32]) {
    assert_eq!(addr as usize % 32, 0);
    // Each checked entry has this exact text extent in this linked client.
    let read = unsafe { std::slice::from_raw_parts(addr.cast::<u32>(), words.len()) };
    assert_eq!(read, words);
}
fn input(s: &[u32]) -> View<u32> {
    View {
        ptr: s.as_ptr(),
        len: s.len() as u32,
    }
}
fn edit(s: &mut [u32]) -> Mut<u32> {
    Mut {
        ptr: s.as_mut_ptr(),
        len: s.len() as u32,
    }
}
fn reference(mix: bool, b: u32, s: &[u32], d: &mut [u32]) -> u32 {
    if mix && s.is_empty() {
        return b;
    }
    if let Some(x) = d.first_mut() {
        *x = if mix {
            (s[0] ^ b).wrapping_add(*x)
        } else {
            *x ^ b
        };
        *x
    } else if mix {
        s[0]
    } else {
        b
    }
}
fn word(x: u32) -> Val {
    Val::Int(x.into())
}
fn view(s: &[u32]) -> Val {
    Val::Slice(s.iter().copied().map(word).collect())
}

fn compare(mix: bool, file: &str) {
    let (graph, _) = laser_ir::load_k_selection(std::path::Path::new(file)).unwrap();
    assert!(graph.diagnostics.is_empty() && graph.modules.iter().all(|m| !m.has_errors()));
    let name = if mix { "mix" } else { "deposit" };
    let m = graph.modules.iter().find(|m| m.name == name).unwrap();
    let vals = [0, 1, 7, 0x80000000, u32::MAX - 1, u32::MAX];
    let mut count = 0;
    for &bias in &vals {
        for &x in &vals {
            for &y in &vals {
                for slen in 0..=if mix { 2 } else { 0 } {
                    for len in 0..=3 {
                        let source = [111, x, 19, 222];
                        let dest = [123, y, 9, 29, 456];
                        let s = &source[1..1 + slen];
                        let mut want = dest;
                        let result = reference(mix, bias, s, &mut want[1..1 + len]);
                        let d = view(&dest[1..1 + len]);
                        let mut args = if mix {
                            vec![word(bias), view(s), d]
                        } else {
                            vec![d, word(bias)]
                        };
                        let got = PilotState::new_program(m, &graph.modules, 1_000)
                            .eval_fn(name, &mut args);
                        assert_eq!(got, ExecOutcome::Return(word(result)));
                        assert_eq!(args[if mix { 2 } else { 0 }], view(&want[1..1 + len]));
                        if mix {
                            assert_eq!(args[1], view(s));
                            #[cfg(order)]
                            order::check(bias, s, dest, len, want, result);
                        }
                        for k in 0..if mix { 3 } else { 4 } {
                            let mut cells = dest;
                            let dst = &mut cells[1..1 + len];
                            let mut out = [11, !result, 22];
                            let p = &mut out[1];
                            // All callers use the generated ABI and distinct storage.
                            let status = unsafe {
                                match (mix, k) {
                                    (true, 0) => rust_mix(bias, input(s), edit(dst), p),
                                    (true, 1) => dirty_mix(bias, input(s), edit(dst), p),
                                    (true, _) => {
                                        *p = mixed::mix(bias, s, dst).unwrap();
                                        0
                                    }
                                    (false, 0) => rust_deposit(edit(dst), bias, p),
                                    (false, 1) => dirty_deposit(edit(dst), bias, p),
                                    (false, 2) => {
                                        *p = original::deposit(dst, bias).unwrap();
                                        0
                                    }
                                    (false, _) => {
                                        *p = other::deposit(dst, bias).unwrap();
                                        0
                                    }
                                }
                            };
                            assert_eq!(status, 0);
                            assert_eq!(out, [11, result, 22]);
                            assert_eq!(cells, want);
                            assert_eq!(source, [111, x, 19, 222]);
                        }
                        count += 1;
                    }
                }
            }
        }
    }
    println!("{name}: {count} Pilot / matched Rust / linked cases");
}

#[cfg(not(order))]
fn batch<const MODE: u8, const MIX: bool>(n: u32, varied: bool) -> (u128, u32) {
    let mut values = black_box([5u32, 9]);
    let mut b = black_box(12345u32);
    let source = black_box([17u32, 23]);
    let start = std::time::Instant::now();
    for i in 0..n {
        let s = &source[..if varied && i % 8 == 0 { 0 } else { 2 }];
        let dst = &mut values[..if varied && i % 4 == 1 { 0 } else { 2 }];
        let mut v = 0;
        let st = unsafe {
            match (MODE, MIX) {
                (0, true) => rust_mix(b, input(s), edit(dst), &mut v),
                (0, false) => rust_deposit(edit(dst), b, &mut v),
                (1, true) => mixed::laser_mix(
                    b,
                    mixed::LaserSlice {
                        ptr: s.as_ptr(),
                        len: s.len() as u32,
                    },
                    mixed::LaserMutSlice {
                        ptr: dst.as_mut_ptr(),
                        len: dst.len() as u32,
                    },
                    &mut v,
                ),
                (1, false) => original::laser_deposit(edit(dst), b, &mut v),
                (2, false) => other::alt_deposit(
                    other::LaserMutSlice {
                        ptr: dst.as_mut_ptr(),
                        len: dst.len() as u32,
                    },
                    b,
                    &mut v,
                ),
                _ => {
                    v = reference(MIX, b, s, dst);
                    0
                }
            }
        };
        assert_eq!(st, 0);
        b = v.wrapping_add(i);
    }
    let result = black_box(b ^ values[0]);
    (start.elapsed().as_nanos(), result)
}

#[cfg(not(order))]
fn timed<const MIX: bool>() {
    for varied in [false, true] {
        let mut order = vec![0, 1, 3];
        if !MIX {
            order.push(2);
        }
        for pair in 0..=30 {
            let mut result = None;
            order.rotate_left(1);
            for &mode in &order {
                let n = 2_000_000;
                let (ns, r) = match mode {
                    0 => batch::<0, MIX>(n, varied),
                    1 => batch::<1, MIX>(n, varied),
                    2 => batch::<2, MIX>(n, varied),
                    _ => batch::<3, MIX>(n, varied),
                };
                assert_eq!(*result.get_or_insert(r), r);
                if pair > 0 {
                    println!("{MIX},{varied},{pair},{mode},{ns},{r}");
                }
            }
        }
    }
}
fn main() {
    live(original::laser_deposit as *const (), ONE);
    live(other::alt_deposit as *const (), TWO);
    live(mixed::laser_mix as *const (), THREE);
    if std::env::args().len() == 1 {
        #[cfg(order)]
        order::run();
        #[cfg(not(order))]
        {
            timed::<false>();
            timed::<true>();
        }
        return;
    }
    if std::env::args().nth(3).as_deref() == Some("words") {
        assert_eq!((ONE.len(), THREE.len()), (7, 14));
        live(rust_deposit as *const (), ONE);
        live(rust_mix as *const (), THREE);
        println!("matched Rust: 7/7 deposit and 14/14 mix words at live addresses");
    }
    compare(false, &std::env::args().nth(1).unwrap());
    compare(true, &std::env::args().nth(2).unwrap());
}
