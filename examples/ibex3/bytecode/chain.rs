//! @ref LLP 0046.039#revision — identical contiguous work, no graph or stopping test.
#![allow(dead_code, unused_imports, unexpected_cfgs)]
mod exact;
mod indexed;
mod pairs;
mod portable;
mod scalar;
mod vector;
use std::hint::black_box;
type Run = fn(&[u64], &[u64], &mut [u64], &mut [u64]) -> u64;

fn valid(d: &[u64], u: &[u64], l: &[u64], a: &[u64]) -> bool {
    d.len() % 4 == 0 && d.len() == u.len() && d.len() == l.len() && d.len() == a.len()
}

#[inline(never)]
fn rust(d: &[u64], u: &[u64], l: &mut [u64], a: &mut [u64]) -> u64 {
    if !valid(d, u, l, a) {
        return 0;
    }
    let mut state = [0; 4];
    for (((kill, uses), live), after) in d
        .rchunks_exact(4)
        .zip(u.rchunks_exact(4))
        .zip(l.rchunks_exact_mut(4))
        .zip(a.rchunks_exact_mut(4))
    {
        for j in 0..4 {
            after[j] = state[j] & !kill[j];
            state[j] = after[j] | uses[j];
            live[j] = state[j];
        }
    }
    1
}

#[inline(never)]
fn authored(d: &[u64], u: &[u64], l: &mut [u64], a: &mut [u64]) -> u64 {
    if !valid(d, u, l, a) {
        return 0;
    }
    if d.is_empty() {
        return 1;
    }
    // SAFETY: disjoint outputs, equal initialized lengths. Each nonempty
    // trip moves all four end pointers back one full 32-byte row before
    // access. The counter reaches zero before crossing any start.
    unsafe {
        std::arch::asm!(
            "movi v0.2d, #0","movi v1.2d, #0",
            "2:", "ldp q2,q3,[x9,#-32]!", "ldp q4,q5,[x10,#-32]!",
            "bic v2.16b,v0.16b,v2.16b", "bic v3.16b,v1.16b,v3.16b",
            "orr v0.16b,v2.16b,v4.16b", "orr v1.16b,v3.16b,v5.16b",
            "stp q2,q3,[x11,#-32]!", "stp q0,q1,[x12,#-32]!",
            "subs {count},{count},#1", "b.ne 2b",
            count=inout(reg) (d.len()/4)=>_,
            inout("x9") d.as_ptr_range().end=>_, inout("x10") u.as_ptr_range().end=>_,
            inout("x11") a.as_mut_ptr_range().end=>_,inout("x12") l.as_mut_ptr_range().end=>_,
            out("v0") _,out("v1") _,out("v2") _,out("v3") _,out("v4") _,out("v5") _,
            options(nostack)
        )
    }
    1
}

macro_rules! wrap {
    ($name:ident) => {
        fn $name(d: &[u64], u: &[u64], l: &mut [u64], a: &mut [u64]) -> u64 {
            $name::run(d, u, l, a).unwrap()
        }
    };
}
wrap!(exact);
wrap!(portable);
wrap!(indexed);
wrap!(scalar);
wrap!(vector);

fn oracle(d: &[u64], u: &[u64], l: &mut [u64], a: &mut [u64]) -> u64 {
    if !valid(d, u, l, a) {
        return 0;
    }
    for i in (0..d.len()).rev() {
        a[i] = l.get(i + 4).copied().unwrap_or(0) & !d[i];
        l[i] = a[i] | u[i];
    }
    1
}

fn exercise(lengths: &[usize], f: Run) -> impl FnMut() + '_ {
    let n = lengths.iter().sum::<usize>() * 4;
    let mut data = (0..n + 1)
        .map(|i| (i as u64).wrapping_mul(0x9e3779b97f4a7c15))
        .collect::<Vec<_>>();
    // Overlap the immutable views, changing data on each row.
    data[0] = 42;
    let mut a = vec![0; n];
    let mut l = vec![0; n];
    move || {
        let mut j = 0;
        for &steps in black_box(lengths) {
            let end = j + 4 * steps;
            let ok = f(
                &data[j..end],
                &data[j + 1..end + 1],
                &mut l[j..end],
                &mut a[j..end],
            );
            assert_eq!(ok, 1);
            j = end;
        }
        black_box((&l, &a));
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mode = args.next().unwrap();
    let lengths: Vec<usize> = args.map(|s| s.parse().unwrap()).collect();
    if mode == "check" {
        for n in 0..=536 {
            let data = (0..n + 1)
                .map(|i| (i as u64 + 71).wrapping_mul(0x123456789abcdef))
                .collect::<Vec<_>>();
            for shorten in 0..=4 {
                let cut = |i| usize::from(shorten == i && n > 0);
                let d = &data[..n - cut(1)];
                let u = &data[1..n + 1 - cut(2)];
                let mut want = (vec![3; n + 2], vec![4; n + 2]);
                let ok = oracle(
                    d,
                    u,
                    &mut want.0[1..n + 1 - cut(3)],
                    &mut want.1[1..n + 1 - cut(4)],
                );
                for f in [
                    exact as Run,
                    scalar,
                    portable,
                    indexed,
                    rust,
                    authored,
                    vector,
                ] {
                    let mut got = (vec![3; n + 2], vec![4; n + 2]);
                    let r = f(
                        d,
                        u,
                        &mut got.0[1..n + 1 - cut(3)],
                        &mut got.1[1..n + 1 - cut(4)],
                    );
                    assert_eq!(r, ok);
                    assert_eq!(got, want);
                }
            }
        }
        return;
    }
    for (name, ns) in [("three", &[3][..]), ("four", &[4]), ("runs", &lengths)] {
        for (case, base, candidate) in [
            ("noise", rust as Run, rust as Run),
            ("scalar", rust, scalar),
            ("portable", rust, portable),
            ("exact", rust, exact),
            ("authored", rust, authored),
            ("vector", rust, vector),
            ("stores", indexed, exact),
            ("schedule", authored, exact),
            ("words", portable, exact),
        ] {
            pairs::pair(
                &mode,
                name,
                case,
                exercise(ns, base),
                exercise(ns, candidate),
            );
        }
    }
}
