//! @ref LLP 0049.017.012.002#experiment-and-decision
//! Use one raw ABI and the same dispatch loop. The client owns every
//! allocation. No K entry can alias the separate result slots.
use laser_pilot::{ExecOutcome, PilotState, Val};
use std::{hint::black_box, time::Instant};

mod blocks;
mod tones {
    include!(concat!(env!("OUT_DIR"), "/tones/tones.rs"));
}
mod grouped;
mod intrinsic;
mod levels {
    include!(concat!(env!("OUT_DIR"), "/signal/signal.rs"));
}
mod changes {
    include!(concat!(env!("OUT_DIR"), "/changes/changes.rs"));
}
mod w {
    include!(concat!(env!("OUT_DIR"), "/rotated/integrate.rs"));
}
mod r {
    include!(concat!(env!("OUT_DIR"), "/score/score.rs"));
}
mod filters {
    include!(concat!(env!("OUT_DIR"), "/filters/filters.rs"));
}
mod sensor {
    include!(concat!(env!("OUT_DIR"), "/hold/hold.rs"));
}
mod paired {
    include!(concat!(env!("OUT_DIR"), "/match_key/match_key.rs"));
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
_dirty_match:
    movk x0,#51966,lsl #32
    movk x1,#1000,lsl #32
    movk x2,#65535,lsl #48
    b _laser_match_key
_dirty_turn:
    movk x1,#51966,lsl #32
    b _turn_integrate
_dirty_four:
    movk x1,#65535,lsl #48
    movk x2,#51966,lsl #32
    b _four_score
_dirty_duo:
    movk x1,#51966,lsl #32
    movk x2,#65535,lsl #48
    b _duo_score
_dirty_lanes:
    movk x1,#65535,lsl #48
    movk x2,#51966,lsl #32
    b _lanes_score
_dirty_choose:
    movk x1,#65535,lsl #48
    movk x2,#51966,lsl #32
    b _choose_score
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
    fn vector_score(x: View, bias: u32, out: *mut u32) -> u32;
    fn eight_score(x: View, bias: u32, out: *mut u32) -> u32;
    fn duo_score(x: View, bias: u32, out: *mut u32) -> u32;
    fn ramp_score(x: View, bias: u32, out: *mut u32) -> u32;
    fn alternate_integrate(x: Edit, out: *mut u32) -> u32;
    fn stair_score(x: View, bias: u32, out: *mut u32) -> u32;
    fn dispatch_score(x: View, bias: u32, out: *mut u32) -> u32;
    fn peeled_score(x: View, bias: u32, out: *mut u32) -> u32;
    fn dirty_duo(x: View, bias: u32, out: *mut u32) -> u32;
    fn two_score(x: View, bias: u32, out: *mut u32) -> u32;
    fn pairs_score(x: View, bias: u32, out: *mut u32) -> u32;
    fn split_score(x: View, bias: u32, out: *mut u32) -> u32;
    fn batch_score(x: View, bias: u32, out: *mut u32) -> u32;
    fn lanes_score(x: View, bias: u32, out: *mut u32) -> u32;
    fn dirty_lanes(x: View, bias: u32, out: *mut u32) -> u32;
    fn four_score(x: View, bias: u32, out: *mut u32) -> u32;
    fn narrow_score(x: View, bias: u32, out: *mut u32) -> u32;
    fn dirty_turn(x: Edit, out: *mut u32) -> u32;
    fn dirty_four(x: View, bias: u32, out: *mut u32) -> u32;
    fn turn_integrate(x: Edit, out: *mut u32) -> u32;
    fn stride_integrate(x: Edit, out: *mut u32) -> u32;
    fn scalar_score(x: View, bias: u32, out: *mut u32) -> u32;
    fn weight_score(x: View, bias: u32, out: *mut u32) -> u32;
    fn choose_score(x: View, bias: u32, out: *mut u32) -> u32;
    fn total_score(x: View, bias: u32, out: *mut u32) -> u32;
    fn dirty_match(a: u32, b: u32, x: u32, y: u32, out: *mut u32) -> u32;
    fn dirty_choose(x: View, bias: u32, out: *mut u32) -> u32;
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
const PAIRS: [Pair; 29] = [
    ("vector", stride_integrate, vector_score),
    ("eight", stride_integrate, eight_score),
    ("duo", stride_integrate, duo_score),
    ("ramp", stride_integrate, ramp_score),
    ("peeled", stride_integrate, peeled_score),
    ("intrinsic", stride_integrate, intrinsic::score),
    ("intrinsic16", stride_integrate, intrinsic::score16),
    ("same", stride_integrate, iterator_read),
    ("batch", w::laser_integrate, batch_score),
    ("lanes", w::laser_integrate, lanes_score),
    ("early", stride_integrate, batch_score),
    ("turn", turn_integrate, four_score),
    ("two", w::laser_integrate, two_score),
    ("pairs", w::laser_integrate, pairs_score),
    ("split", w::laser_integrate, split_score),
    ("four", w::laser_integrate, four_score),
    ("stride", stride_integrate, weight_score),
    ("both", stride_integrate, four_score),
    ("grouped", iterator_write, grouped::score),
    ("narrow", iterator_write, narrow_score),
    ("top", top_integrate, r::laser_score),
    ("bottom", w::laser_integrate, r::laser_score),
    ("choose", w::laser_integrate, choose_score),
    ("weight", w::laser_integrate, weight_score),
    ("total", w::laser_integrate, total_score),
    ("scalar", iterator_write, scalar_score),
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
    let delta = load("changes");
    let change = delta.modules.iter().find(|m| m.name == "changes").unwrap();
    let keys = load("match_key");
    let key_module = keys.modules.iter().find(|m| m.name == "match_key").unwrap();
    for a in [0, 1, 65535, 0x80000000, u32::MAX] {
        for b in [a, a.wrapping_add(1), a.rotate_left(16), !a] {
            let (x, y) = (a ^ 0xbaab1234, b ^ 0xa1100001);
            let expected = if a == b {
                x.wrapping_mul(2) ^ y
            } else {
                y.wrapping_mul(2) ^ x
            };
            let mut args = [a, b, x, y].map(|n| Val::Int(n.into()));
            assert_eq!(
                PilotState::new_program(key_module, &keys.modules, 1000)
                    .eval_fn("match_key", &mut args),
                ExecOutcome::Return(Val::Int(expected.into()))
            );
            assert_eq!(paired::match_key(a, b, x, y), Ok(expected));
            let mut observed = !expected;
            assert_eq!(unsafe { dirty_match(a, b, x, y, &mut observed) }, 0);
            assert_eq!(observed, expected);
        }
    }
    let tone = load("tones");
    let pixels = tone.modules.iter().find(|m| m.name == "tones").unwrap();
    let signal = load("signal");
    let levels = signal.modules.iter().find(|m| m.name == "signal").unwrap();
    let filter = load("filters");
    let filters = filter.modules.iter().find(|m| m.name == "filters").unwrap();
    let sensor = load("hold");
    let hold = sensor.modules.iter().find(|m| m.name == "hold").unwrap();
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
        let seed = [0, 17, u32::MAX, 0x80000000][count % 4];
        let mut encoded = Vec::new();
        let mut expected = 0u32;
        for (i, &v) in src.iter().enumerate() {
            let d = v ^ if i == 0 { seed } else { src[i - 1] };
            encoded.push(d);
            expected = expected.wrapping_add(d);
        }
        let mut args = [val(&src), Val::Int(seed.into())];
        assert_eq!(
            PilotState::new_program(change, &delta.modules, 2_000_000)
                .eval_fn("changes", &mut args),
            ExecOutcome::Return(Val::Int(expected.into()))
        );
        assert_eq!(args[0], val(&encoded));
        let mut data = vec![99];
        data.extend(&src);
        data.push(47);
        assert_eq!(changes::changes(&mut data[1..=n], seed), Ok(expected));
        assert_eq!(&data[1..=n], encoded);
        assert_eq!((data[0], data[n + 1]), (99, 47));

        let total = src
            .iter()
            .filter(|&&v| v != 0)
            .fold(0u32, |a, v| a.wrapping_add(v.wrapping_sub(seed)));
        let mut args = [val(&src), Val::Int(seed.into())];
        assert_eq!(
            PilotState::new_program(levels, &signal.modules, 2_000_000)
                .eval_fn("signal", &mut args),
            ExecOutcome::Return(Val::Int(total.into()))
        );
        let mut samples = vec![71];
        samples.extend(&src);
        samples.push(89);
        assert_eq!(levels::signal(&samples[1..=n], seed), Ok(total));
        assert_eq!(&samples[1..=n], &src);
        assert_eq!((samples[0], samples[n + 1]), (71, 89));

        let keyed = src.iter().fold(0u32, |s, &v| s.wrapping_add(v ^ seed));
        let plain = src.iter().fold(0u32, |s, &v| s.wrapping_add(v));
        let mut args = [val(&src), Val::Int(seed.into())];
        assert_eq!(
            PilotState::new_program(pixels, &tone.modules, 2_000_000).eval_fn("tones", &mut args),
            ExecOutcome::Return(Val::Int((keyed | plain).into()))
        );
        assert_eq!(tones::tones(&samples[1..=n], seed), Ok(keyed | plain));
        assert_eq!(&samples[1..=n], &src);
        assert_eq!((samples[0], samples[n + 1]), (71, 89));

        let mut running = seed;
        let mut filtered = src.clone();
        for (i, v) in filtered.iter_mut().enumerate() {
            if *v != 0 {
                running |= *v ^ i as u32;
            }
            *v = running;
        }
        let mut args = [val(&src), Val::Int(seed.into())];
        assert_eq!(
            PilotState::new_program(filters, &filter.modules, 2_000_000)
                .eval_fn("filters", &mut args),
            ExecOutcome::Return(Val::Int(running.into()))
        );
        assert_eq!(args[0], val(&filtered));
        let mut data = vec![19];
        data.extend(&src);
        data.push(57);
        assert_eq!(filters::filters(&mut data[1..=n], seed), Ok(running));
        assert_eq!(&data[1..=n], filtered);
        assert_eq!((data[0], data[n + 1]), (19, 57));

        let mut last = seed;
        let mut missing = 0u32;
        let mut readings = src.clone();
        for value in &mut readings {
            if *value != 0 {
                last = *value
            } else {
                missing += 1;
            }
            *value = last;
        }
        let mut sensor_args = [val(&src), Val::Int(seed.into())];
        assert_eq!(
            PilotState::new_program(hold, &sensor.modules, 2_000_000)
                .eval_fn("hold", &mut sensor_args),
            ExecOutcome::Return(Val::Int(missing.into()))
        );
        assert_eq!(sensor_args[0], val(&readings));
        let mut cells = vec![23];
        cells.extend(&src);
        cells.push(97);
        assert_eq!(sensor::hold(&mut cells[1..=n], seed), Ok(missing));
        assert_eq!(&cells[1..=n], readings);
        assert_eq!((cells[0], cells[n + 1]), (23, 97));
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
        // Exercise the Cartesian product even when timing a subset.
        let writers = [
            top_integrate as Write,
            w::laser_integrate,
            stride_integrate,
            turn_integrate,
            alternate_integrate,
        ];
        let readers = [
            r::laser_score as Read,
            weight_score,
            total_score,
            choose_score,
            two_score,
            pairs_score,
            split_score,
            four_score,
            batch_score,
            lanes_score,
            vector_score,
            eight_score,
            duo_score,
            ramp_score,
            peeled_score,
            dispatch_score,
            stair_score,
        ];
        let combinations = writers
            .into_iter()
            .flat_map(|w| readers.map(|r| ("proof", w, r)));
        for (_, write, read) in PAIRS.into_iter().chain(combinations).chain([
            ("dirty", dirty_write as Write, dirty_read as Read),
            ("dirty_duo", dirty_turn as Write, dirty_duo as Read),
            ("dirty_lanes", dirty_turn as Write, dirty_lanes as Read),
            ("dirty_group", dirty_turn as Write, dirty_four as Read),
            ("dirty_choose", dirty_write as Write, dirty_choose as Read),
        ]) {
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
    mode: Mode,
) -> (u128, u64) {
    let mut sum = 0u64;
    let start = Instant::now();
    for cells in data.chunks_exact_mut(n) {
        let mut slots = [0u32; 2];
        unsafe {
            if !matches!(mode, Mode::Reader) {
                assert_eq!(write(edit(cells), slots.as_mut_ptr()), 0);
            } else {
                slots[0] = 17;
            }
            if let Some(f) = read {
                assert_eq!(f(view(cells), slots[0], &mut slots[1]), 0)
            }
        }
        sum += slots[0] as u64;
        if !matches!(mode, Mode::Writer) {
            sum += slots[1] as u64
        }
    }
    black_box(data);
    (start.elapsed().as_nanos(), sum)
}

#[derive(Copy, Clone)]
enum Mode {
    Writer,
    Reader,
    Chain,
}

// Shuffle arms, slots and offsets separately. A full block puts
// each arm in each execution slot exactly once, without preserving
// a fixed predecessor order across the block.
fn shuffle<T>(items: &mut [T], seed: &mut u32) {
    for i in (1..items.len()).rev() {
        *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        items.swap(i, ((*seed as u64 * (i + 1) as u64) >> 32) as usize);
    }
}

fn main() {
    check();
    if std::env::var_os("LASER_ENTRY_BLOCKS").is_some() {
        return blocks::trial();
    }
    println!("n,pct,mode,round,arm,ns");
    let edges = std::env::var_os("LASER_ENTRY_EDGES").is_some();
    let sizes: &[usize] = if edges {
        &[1, 3, 4, 7, 8, 15, 8388609]
    } else {
        &[16, 17, 256, 257, 4095, 4096]
    };
    for &n in sizes {
        for pct in [0, 50, 100] {
            if edges && pct != 50 {
                continue;
            }
            for (name, mode) in [
                ("writer", Mode::Writer),
                ("reader", Mode::Reader),
                ("chain", Mode::Chain),
            ] {
                if edges && matches!(mode, Mode::Writer) {
                    continue;
                }
                let mut arms = PAIRS
                    .iter()
                    .filter(|(id, _, _)| match mode {
                        Mode::Writer => matches!(
                            *id,
                            "top"
                                | "bottom"
                                | "turn"
                                | "stride"
                                | "iterator"
                                | "indexed"
                                | "ordered"
                        ),
                        Mode::Reader => {
                            !matches!(*id, "top" | "turn" | "stride" | "both" | "early" | "same")
                        }
                        Mode::Chain => true,
                    })
                    .map(|&(id, w, r)| (id, w, (!matches!(mode, Mode::Writer)).then_some(r)))
                    .collect::<Vec<_>>();
                if matches!(mode, Mode::Chain) {
                    arms.push(("fused", fused, None))
                }
                let mut batch = vec![0u32; (262144 / n).max(1) * n];
                let mut seed = (n as u32) ^ ((pct as u32) << 16) ^ (mode as u32);
                let mut slots = (0..arms.len()).collect::<Vec<_>>();
                let mut offsets = slots.clone();
                for round in 0..=21 {
                    let row = (round as usize).saturating_sub(1) % arms.len();
                    if row == 0 {
                        shuffle(&mut arms, &mut seed);
                        shuffle(&mut slots, &mut seed);
                        shuffle(&mut offsets, &mut seed);
                    }
                    let mut origin: Vec<_> = (0..batch.len() / n)
                        .flat_map(|k| input(n, pct, (k as u32).wrapping_mul(0x9e3779b9) ^ round))
                        .collect();
                    if matches!(mode, Mode::Reader) {
                        for cells in origin.chunks_exact_mut(n) {
                            advance(cells, false);
                        }
                    }
                    let mut expected = None;
                    for &slot in &slots {
                        let (arm, w, r) = arms[(slot + offsets[row]) % arms.len()];
                        batch.copy_from_slice(&origin);
                        let (ns, sum) = measure(black_box(&mut batch), n, w, r, mode);
                        assert_eq!(*expected.get_or_insert(sum), sum);
                        if round != 0 {
                            println!("{n},{pct},{name},{round},{arm},{ns}")
                        }
                    }
                }
            }
        }
    }
}
