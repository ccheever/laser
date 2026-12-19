//! @ref LLP 0049.017.012.002#experiment-and-decision
//! Use one raw ABI and the same dispatch loop. The client owns every
//! allocation. No K entry can alias the separate result slots.
use laser_pilot::{ExecOutcome, PilotState, Val};
use std::{hint::black_box, time::Instant};

mod w {
    include!(concat!(env!("OUT_DIR"), "/rotated/integrate.rs"));
}
mod r {
    include!(concat!(env!("OUT_DIR"), "/score/score.rs"));
}
mod reload {
    include!(concat!(env!("OUT_DIR"), "/reload/reload.rs"));
}

type Edit = w::LaserMutSlice<u32>;
type View = r::LaserSlice<u32>;
type Write = unsafe extern "C" fn(Edit, *mut u32) -> u32;
type Read = unsafe extern "C" fn(View, u32, *mut u32) -> u32;
fn edit(x: &mut [u32]) -> Edit {
    Edit {
        ptr: x.as_mut_ptr(),
        len: x.len().try_into().unwrap(),
    }
}
fn view(x: &[u32]) -> View {
    View {
        ptr: x.as_ptr(),
        len: x.len().try_into().unwrap(),
    }
}

std::arch::global_asm!(
    "
.text
.p2align 2
_dirty_write:
    movk x1,#65535,lsl #48
    b _laser_integrate
_dirty_read:
    movk x1,#51966,lsl #32
    movk x2,#65535,lsl #48
    b _laser_score
"
);
unsafe extern "C" {
    fn top_integrate(x: Edit, out: *mut u32) -> u32;
    fn dirty_write(x: Edit, out: *mut u32) -> u32;
    fn dirty_read(x: View, bias: u32, out: *mut u32) -> u32;
}

fn advance(cells: &mut [u32], fuse: bool) -> (u32, u32) {
    let (mut speed, mut pos, mut sum) = (0u32, 0u32, 0u32);
    for (i, v) in cells.iter_mut().enumerate() {
        speed = speed.wrapping_add(*v);
        pos = pos.wrapping_add(speed);
        *v = pos;
        if fuse && pos != 0 {
            sum = sum.wrapping_add(pos ^ i as u32)
        }
    }
    (pos, pos.wrapping_add(sum))
}

#[inline(never)]
#[unsafe(no_mangle)]
unsafe extern "C" fn iterator_write(x: Edit, out: *mut u32) -> u32 {
    unsafe {
        *out = advance(std::slice::from_raw_parts_mut(x.ptr, x.len as usize), false).0;
    }
    0
}
#[inline(never)]
#[unsafe(no_mangle)]
unsafe extern "C" fn iterator_read(x: View, bias: u32, out: *mut u32) -> u32 {
    let s = unsafe { std::slice::from_raw_parts(x.ptr, x.len as usize) };
    let result = s.iter().enumerate().fold(bias, |a, (i, &v)| {
        a.wrapping_add(if v != 0 { v ^ i as u32 } else { 0 })
    });
    unsafe { *out = result }
    0
}
#[inline(never)]
#[unsafe(no_mangle)]
unsafe extern "C" fn indexed_write(x: Edit, out: *mut u32) -> u32 {
    let s = unsafe { std::slice::from_raw_parts_mut(x.ptr, x.len as usize) };
    let (mut speed, mut pos) = (0u32, 0u32);
    for i in 0..s.len() {
        speed = speed.wrapping_add(s[i]);
        pos = pos.wrapping_add(speed);
        s[i] = pos;
    }
    unsafe { *out = pos }
    0
}
#[inline(never)]
#[unsafe(no_mangle)]
unsafe extern "C" fn indexed_read(x: View, mut bias: u32, out: *mut u32) -> u32 {
    let s = unsafe { std::slice::from_raw_parts(x.ptr, x.len as usize) };
    for i in 0..s.len() {
        if s[i] != 0 {
            bias = bias.wrapping_add(s[i] ^ i as u32)
        }
    }
    unsafe { *out = bias }
    0
}

// Volatile accesses preserve every ordered event. Ordinary iterators
// above and the fused implementation below are less constrained rivals.
#[inline(never)]
#[unsafe(no_mangle)]
unsafe extern "C" fn ordered_write(x: Edit, out: *mut u32) -> u32 {
    let (mut speed, mut pos) = (0u32, 0u32);
    for i in 0..x.len {
        unsafe {
            let p = x.ptr.add(i as usize);
            speed = speed.wrapping_add(p.read_volatile());
            pos = pos.wrapping_add(speed);
            p.write_volatile(pos);
        }
    }
    unsafe { *out = pos }
    0
}
#[inline(never)]
#[unsafe(no_mangle)]
unsafe extern "C" fn ordered_read(x: View, mut bias: u32, out: *mut u32) -> u32 {
    for i in 0..x.len {
        let v = unsafe { x.ptr.add(i as usize).read_volatile() };
        if v != 0 {
            bias = bias.wrapping_add(v ^ i)
        }
    }
    unsafe { *out = bias }
    0
}
#[inline(never)]
#[unsafe(no_mangle)]
unsafe extern "C" fn fused(x: Edit, out: *mut u32) -> u32 {
    unsafe {
        let (a, b) = advance(std::slice::from_raw_parts_mut(x.ptr, x.len as usize), true);
        *out = a;
        *out.add(1) = b;
    }
    0
}

type Pair = (&'static str, Write, Read);
const PAIRS: [Pair; 5] = [
    ("top", top_integrate, r::laser_score),
    ("bottom", w::laser_integrate, r::laser_score),
    ("iterator", iterator_write, iterator_read),
    ("indexed", indexed_write, indexed_read),
    ("ordered", ordered_write, ordered_read),
];

fn input(n: usize, pct: usize, seed: u32) -> Vec<u32> {
    // Second differences give controlled zero density after integration.
    let (mut last, mut delta, mut x) = (0u32, 0u32, seed);
    (0..n)
        .map(|_| {
            x = x.wrapping_mul(1664525).wrapping_add(1013904223);
            let p = if x as usize % 100 < pct { x | 1 } else { 0 };
            let d = p.wrapping_sub(last);
            let z = d.wrapping_sub(delta);
            last = p;
            delta = d;
            z
        })
        .collect()
}

fn val(a: &[u32]) -> Val {
    Val::Slice(a.iter().map(|&x| Val::Int(x.into())).collect())
}
fn check() {
    let load = |name: &str| {
        let file = std::path::Path::new(file!()).with_file_name(format!("{name}.lsrk"));
        let (g, _) = laser_ir::load_k_selection(&file).unwrap();
        assert!(g.diagnostics.is_empty() && g.modules.iter().all(|m| !m.has_errors()));
        g
    };
    let writer = load("integrate");
    let reader = load("score");
    let mut count = 0;
    let mut cases = vec![vec![1, 0], vec![u32::MAX, 1, 0], vec![0x80000001; 33]];
    for n in (0..=20).chain([31, 32, 63, 64, 255, 256, 1023, 4096]) {
        for pct in [0, 10, 50, 90, 100] {
            for seed in 1..=8 {
                cases.push(input(n, pct, seed));
            }
        }
    }
    for src in cases {
        let n = src.len();
        let mut want = src.clone();
        let (bias, answer) = advance(&mut want, true);
        for (g, name, mut args, expected) in [
            (&writer, "integrate", vec![val(&src)], bias),
            (
                &reader,
                "score",
                vec![val(&want), Val::Int(bias.into())],
                answer,
            ),
        ] {
            let m = g.modules.iter().find(|m| m.name == name).unwrap();
            assert_eq!(
                PilotState::new_program(m, &g.modules, 2_000_000).eval_fn(name, &mut args),
                ExecOutcome::Return(Val::Int(expected.into()))
            );
            assert_eq!(args[0], val(&want));
        }
        for (_, write, read) in
            PAIRS
                .into_iter()
                .chain([("dirty", dirty_write as Write, dirty_read as Read)])
        {
            let mut mem = vec![17];
            mem.extend(&src);
            mem.push(23);
            let mut slots = [99, !bias, !answer, 88];
            let data = &mut mem[1..=n];
            unsafe {
                assert_eq!(write(edit(data), &mut slots[1]), 0);
                assert_eq!(slots, [99, bias, !answer, 88]);
                assert_eq!(data, want);
                assert_eq!(read(view(data), slots[1], &mut slots[2]), 0);
            }
            assert_eq!(slots, [99, bias, answer, 88]);
            assert_eq!(data, want);
            assert_eq!((mem[0], mem[n + 1]), (17, 23));
        }
        let mut copy = src.clone();
        let mut slots = [!bias, !answer];
        assert_eq!(unsafe { fused(edit(&mut copy), slots.as_mut_ptr()) }, 0);
        assert_eq!((copy, slots), (want.clone(), [bias, answer]));
        let mut copy = src.clone();
        let mut sum = 0u32;
        assert_eq!(
            reload::reload(&mut copy),
            Ok((n * (n.saturating_sub(1)) / 2) as u32)
        );
        for (i, x) in copy.iter().enumerate() {
            sum += i as u32;
            assert_eq!(*x, sum)
        }
        if src == [1, 0] {
            assert_eq!((bias, answer), (2, 6));
            // This caller uses two valid linked entries with the wrong wire.
            let mut v = src.clone();
            let w = w::integrate(&mut v).unwrap();
            assert_eq!(r::score(&v, 0), Ok(4));
            assert_eq!(r::score(&v, w), Ok(6));
            assert_eq!(r::score(&src, w), Ok(3));
            assert_eq!(r::score(&[], w), Ok(2));
            v[0] = 0;
            assert_eq!(r::score(&v, w), Ok(5));
        }
        count += 1;
    }
    eprintln!("{count} cases passed including dirty high halves and a miswired control");
}

#[inline(never)]
fn measure(
    data: &mut [u32],
    n: usize,
    write: Write,
    read: Option<Read>,
    both: bool,
) -> (u128, u64) {
    let mut sum = 0u64;
    let start = Instant::now();
    for cells in data.chunks_exact_mut(n) {
        let mut slots = [0u32; 2];
        unsafe {
            assert_eq!(write(edit(cells), slots.as_mut_ptr()), 0);
            if let Some(f) = read {
                assert_eq!(f(view(cells), slots[0], &mut slots[1]), 0)
            }
        }
        sum += slots[0] as u64;
        if both {
            sum += slots[1] as u64
        }
    }
    black_box(data);
    (start.elapsed().as_nanos(), sum)
}

fn main() {
    check();
    println!("n,pct,mode,round,arm,ns");
    for n in [16, 256, 4096] {
        for pct in [0, 50, 100] {
            for both in [false, true] {
                let mode = if both { "chain" } else { "writer" };
                let mut arms = PAIRS
                    .iter()
                    .map(|&(name, w, r)| (name, w, both.then_some(r)))
                    .collect::<Vec<_>>();
                if both {
                    arms.push(("fused", fused, None))
                }
                let mut batch = vec![0u32; 262144];
                for round in 0..=21 {
                    let origin: Vec<_> = (0..batch.len() / n)
                        .flat_map(|k| input(n, pct, (k as u32).wrapping_mul(0x9e3779b9) ^ round))
                        .collect();
                    let mut expected = None;
                    for &(name, w, r) in &arms {
                        batch.copy_from_slice(&origin);
                        let (ns, sum) = measure(black_box(&mut batch), n, w, r, both);
                        assert_eq!(*expected.get_or_insert(sum), sum);
                        if round != 0 {
                            println!("{n},{pct},{mode},{round},{name},{ns}")
                        }
                    }
                    arms.rotate_left(1);
                }
            }
        }
    }
}
