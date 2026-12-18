//! @ref LLP 0049.019.001#revision — eight register slots, immutable
//! overlaps, an exclusive edit and a read after the edit.
use laser_pilot::{ExecOutcome, PilotState, Val};
#[cfg(not(combine))]
mod entry {
    include!(concat!(env!("OUT_DIR"), "/transfer/merge.rs"));
}
#[cfg(combine)]
mod entry {
    include!(concat!(env!("OUT_DIR"), "/transfer/combine.rs"));
}
#[cfg(combine)]
std::arch::global_asm!(
    "
.text
.p2align 2
_dirty_combine:
    movk x1, #51966, lsl #32
    movk x2, #65535, lsl #48
    movk x4, #65535, lsl #32
    movk x6, #51966, lsl #48
    b _laser_combine
"
);
#[cfg(combine)]
unsafe extern "C" {
    fn dirty_combine(
        left: entry::LaserSlice<u32>,
        bias: u32,
        right: entry::LaserSlice<u32>,
        dst: entry::LaserMutSlice<u32>,
        out: *mut u32,
    ) -> u32;
}
#[cfg(combine)]
fn dirty(left: &[u32], bias: u32, right: &[u32], dst: &mut [u32], result: u32) {
    let input = |s: &[u32]| entry::LaserSlice {
        ptr: s.as_ptr(),
        len: s.len() as u32,
    };
    let edit = entry::LaserMutSlice {
        ptr: dst.as_mut_ptr(),
        len: dst.len() as u32,
    };
    let mut out = [77, !result, 88];
    // Exclusive edit and result slot. Only the two immutable views overlap.
    assert_eq!(
        unsafe { dirty_combine(input(left), bias, input(right), edit, &mut out[1]) },
        0
    );
    assert_eq!(out, [77, result, 88]);
}
#[cfg(combine)]
fn invoke(
    left: &[u32],
    right: &[u32],
    dst: &mut [u32],
    bias: u32,
) -> Result<u32, entry::LaserError> {
    entry::combine(left, bias, right, dst)
}
#[cfg(not(combine))]
use entry::merge as invoke;
include!(concat!(env!("OUT_DIR"), "/merge_words.rs"));

fn run(left: &[u32], right: &[u32], d: &mut [u32], mask: u32) -> u32 {
    match (left.first(), right.first(), d.first_mut()) {
        (Some(a), Some(b), Some(c)) => {
            *c &= if cfg!(combine) {
                (a.wrapping_add(mask) ^ b).wrapping_sub(3)
            } else {
                (a ^ mask) | b
            };
            *c
        }
        _ => {
            if cfg!(combine) {
                17
            } else {
                mask
            }
        }
    }
}
fn view(s: &[u32]) -> Val {
    Val::Slice(s.iter().map(|&n| Val::Int(n.into())).collect())
}

fn main() {
    #[cfg(not(combine))]
    let (name, addr) = ("merge", entry::laser_merge as *const ());
    #[cfg(combine)]
    let (name, addr) = ("combine", entry::laser_combine as *const ());
    assert_eq!(addr as usize % 32, 0);
    // The linked entry's interval was checked before launch.
    assert_eq!(
        unsafe { std::slice::from_raw_parts(addr.cast::<u32>(), WORDS.len()) },
        WORDS
    );
    let file = std::env::args().nth(1).unwrap();
    let (graph, _) = laser_ir::load_k_selection(std::path::Path::new(&file)).unwrap();
    assert!(graph.diagnostics.is_empty() && graph.modules.iter().all(|m| !m.has_errors()));
    let ir = graph.modules.iter().find(|m| m.name == name).unwrap();
    let mut count = 0;
    let values = [0, 1, 0x81234567, u32::MAX];
    for i in 0..256 {
        let mask = values[i % 4];
        let contents = [values[(i / 4) % 4], values[(i / 16) % 4], 17, 23];
        let before = [3, values[i / 64], 111, 5];
        for nl in 0..=2 {
            for nr in 0..=2 {
                for nd in 0..=2 {
                    for shift in 0..=2 {
                        let src = contents;
                        let left = &src[..nl];
                        let right = &src[shift..shift + nr];
                        let mut want = before;
                        let expected = run(left, right, &mut want[1..1 + nd], mask);
                        let mut actual = before;
                        let mut args = [
                            view(left),
                            view(right),
                            view(&actual[1..1 + nd]),
                            Val::Int(mask.into()),
                        ];
                        if cfg!(combine) {
                            args[1..].rotate_right(1);
                        }
                        let got = PilotState::new_program(ir, &graph.modules, 1000)
                            .eval_fn(name, &mut args);
                        if cfg!(combine) {
                            args[1..].rotate_left(1);
                        }
                        assert_eq!(got, ExecOutcome::Return(Val::Int(expected.into())));
                        assert_eq!(
                            &args[..3],
                            &[view(left), view(right), view(&want[1..1 + nd])]
                        );
                        assert_eq!(
                            invoke(left, right, &mut actual[1..1 + nd], mask),
                            Ok(expected)
                        );
                        assert_eq!(actual, want);
                        #[cfg(combine)]
                        {
                            let mut high = before;
                            dirty(left, mask, right, &mut high[1..1 + nd], expected);
                            assert_eq!(high, want);
                        }
                        assert_eq!(src, contents);
                        count += 1;
                    }
                }
            }
        }
    }
    println!("{name}: {count} Pilot / safe Rust / linked cases");
}
