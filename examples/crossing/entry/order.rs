//! @ref LLP 0049.017.010.002#physical-order-of-continuations
//! Same ABI and indirect call site for all linked layouts.
use super::{Mut, View, edit, input, live, rust_mix};
use std::hint::black_box;
use std::time::Instant;

type Mix = unsafe extern "C" fn(u32, View<u32>, Mut<u32>, *mut u32) -> u32;
unsafe extern "C" {
    fn small_mix(b: u32, s: View<u32>, d: Mut<u32>, out: *mut u32) -> u32;
    fn hoist_mix(b: u32, s: View<u32>, d: Mut<u32>, out: *mut u32) -> u32;
    fn forward_mix(b: u32, s: View<u32>, d: Mut<u32>, out: *mut u32) -> u32;
    fn once_mix(b: u32, s: View<u32>, d: Mut<u32>, out: *mut u32) -> u32;
    fn save_mix(b: u32, s: View<u32>, d: Mut<u32>, out: *mut u32) -> u32;
    fn copy_mix(b: u32, s: View<u32>, d: Mut<u32>, out: *mut u32) -> u32;
    fn laser_mix(b: u32, s: View<u32>, d: Mut<u32>, out: *mut u32) -> u32;
    fn dirty_choice(b: u32, s: View<u32>, d: Mut<u32>, out: *mut u32, target: Mix) -> u32;
}
std::arch::global_asm!(
    "
.text
.p2align 2
_dirty_choice:
    movk x0, #65535, lsl #32
    movk x2, #51966, lsl #48
    movk x4, #65535, lsl #32
    br x6
"
);

include!(concat!(env!("OUT_DIR"), "/layouts.rs"));
const ARMS: [(&str, Mix, &[u32]); 8] = [
    ("rust", rust_mix, HOIST),
    ("small", small_mix, FORWARD),
    ("hoist", hoist_mix, HOIST),
    ("forward", forward_mix, FORWARD),
    ("once", once_mix, ONCE),
    ("save", save_mix, SAVE),
    ("shared", laser_mix, super::THREE),
    ("copy", copy_mix, super::THREE),
];

pub fn check(bias: u32, s: &[u32], before: [u32; 5], len: usize, want: [u32; 5], result: u32) {
    for (name, call, _) in ARMS {
        let mut d = before;
        let mut out = [11, !result, 22];
        let dst = edit(&mut d[1..1 + len]);
        // Only unused high bits vary. All storage is valid and disjoint.
        let status = unsafe { dirty_choice(bias, input(s), dst, &mut out[1], call) };
        assert_eq!((status, out, d), (0, [11, result, 22], want), "{name}");
    }
}

#[inline(never)]
fn batch(call: Mix, task: usize) -> (u128, u32) {
    let s = black_box([17, 23]);
    let mut d = black_box([5, 9]);
    let mut b = black_box(12345);
    let now = Instant::now();
    for i in 0u32..2_000_000 {
        let src = input(&s[..if task == 1 && i % 8 == 0 { 0 } else { 2 }]);
        let dst = edit(
            &mut d[..if task == 2 || task == 1 && i % 4 == 1 {
                0
            } else {
                2
            }],
        );
        let mut y = 0;
        assert_eq!(unsafe { call(b, src, dst, &mut y) }, 0);
        b = y.wrapping_add(i);
    }
    let sum = black_box(b ^ d[0]);
    (now.elapsed().as_nanos(), sum)
}

pub fn run() {
    for (name, call, words) in ARMS {
        live(call as *const (), words);
        eprintln!("{name} {:p} {} bytes", call as *const (), 4 * words.len());
    }
    for round in 0..=32 {
        for offset in 0..3 {
            let task = (round + offset) % 3;
            let mut expected = None;
            for slot in 0..ARMS.len() {
                let i = (slot + round) % ARMS.len();
                let (name, call, _) = ARMS[i];
                let (ns, sum) = batch(black_box(call), task);
                assert_eq!(*expected.get_or_insert(sum), sum);
                if round > 0 {
                    println!("{task},{round},{name},{ns},{sum}");
                }
            }
        }
    }
}
