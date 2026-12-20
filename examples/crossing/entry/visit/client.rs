//! @ref LLP 0049.017.013.004#discriminators
use laser_ir::IrModule;
use laser_pilot::{ExecOutcome, PilotState, Val};
use std::{hint::black_box, time::Instant};

#[repr(C)]
struct View {
    ptr: *mut u32,
    len: u32,
}

type Lift = unsafe extern "C" fn(View, View, u32, *mut u32) -> u32;
type Repair = unsafe extern "C" fn(View, View, u32, u32, *mut u32) -> u32;
#[allow(dead_code)]
unsafe extern "C" {
    fn bottom_lift(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn inner_lift(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn bottom_repair(a: View, b: View, s: u32, m: u32, o: *mut u32) -> u32;
    fn inner_repair(a: View, b: View, s: u32, m: u32, o: *mut u32) -> u32;
    fn laser_lift(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn laser_thin(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn ordered_lift(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn early_lift(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn fast_lift(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn scalar_lift(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn calls_lift(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn laser_repair(a: View, b: View, s: u32, m: u32, o: *mut u32) -> u32;
    fn fast_repair(a: View, b: View, s: u32, m: u32, o: *mut u32) -> u32;
    fn scalar_repair(a: View, b: View, s: u32, m: u32, o: *mut u32) -> u32;
    fn calls_repair(a: View, b: View, s: u32, m: u32, o: *mut u32) -> u32;
}

#[derive(Clone, Copy)]
enum Method {
    Pair(Lift),
    Sparse(Repair),
}
use Method::*;

#[cfg(all(group_trial, not(frame_trial)))]
include!("../groups/arms.rs");

#[cfg(return_trial)]
include!("../returns/arms.rs");

#[cfg(effect_trial)]
include!("../effects/arms.rs");

#[cfg(all(window_trial, not(interval_trial)))]
include!("../windows/arms.rs");

#[cfg(interval_trial)]
include!("../intervals/arms.rs");

#[cfg(layout_trial)]
include!("../layout/arms.rs");

#[cfg(all(frame_trial, not(any(return_trial, effect_trial, window_trial, layout_trial))))]
include!("../frames/arms.rs");

#[cfg(join_trial)]
include!("../joins/arms.rs");

#[cfg(all(value_trial, not(group_trial)))]
include!("../values/arms.rs");

#[cfg(not(value_trial))]
fn methods(repair: bool, _name: &str) -> Vec<(&'static str, Method)> {
    if repair {
        vec![
            ("k", Sparse(laser_repair)),
            ("bottom", Sparse(bottom_repair)),
            ("inner", Sparse(inner_repair)),
            ("same", Sparse(laser_repair)),
            ("rust", Sparse(fast_repair)),
            ("scalar", Sparse(scalar_repair)),
            ("calls", Sparse(calls_repair)),
        ]
    } else {
        vec![
            ("k", Pair(laser_lift)),
            ("bottom", Pair(bottom_lift)),
            ("inner", Pair(inner_lift)),
            ("same", Pair(laser_lift)),
            ("ordered", Pair(ordered_lift)),
            ("early", Pair(early_lift)),
            ("thin", Pair(laser_thin)),
            ("rust", Pair(fast_lift)),
            ("scalar", Pair(scalar_lift)),
            ("calls", Pair(calls_lift)),
        ]
    }
}

fn invoke(f: Method, x: &mut [u32], y: &mut [u32], s: u32, m: u32) -> u32 {
    let view = |a: &mut [u32]| View {
        ptr: a.as_mut_ptr(),
        len: a.len().try_into().unwrap(),
    };
    let mut out = [0xbeef, !s, 0xfeed];
    let code = unsafe {
        match f {
            Pair(pair) => pair(view(x), view(y), s, &mut out[1]),
            Sparse(sparse) => sparse(view(x), view(y), s, m, &mut out[1]),
        }
    };
    assert_eq!((code, out[0], out[2]), (0, 0xbeef, 0xfeed));
    out[1]
}

fn pilot(name: &str, modules: &[IrModule], x: &mut [u32], y: &mut [u32], s: u32, m: u32) -> u32 {
    let val = |a: &[u32]| Val::Slice(a.iter().map(|v| Val::Int((*v).into())).collect());
    let mut args = vec![val(x), val(y), Val::Int(s.into())];
    if matches!(name, "repair" | "ribbon" | "echo" | "mark") {
        args.push(Val::Int(m.into()));
    }
    let mut state = PilotState::new_program(&modules[0], modules, 2_000_000);
    let ExecOutcome::Return(Val::Int(res)) = state.eval_fn(name, &mut args) else {
        panic!("Pilot {name}")
    };
    for (arg, a) in args.iter().zip([x, y]) {
        let Val::Slice(vs) = arg else { panic!() };
        assert_eq!(vs.len(), a.len());
        for (v, t) in vs.iter().zip(a) {
            let Val::Int(w) = v else { panic!() };
            *t = (*w).try_into().unwrap();
        }
    }
    res.try_into().unwrap()
}

// Different computation from the two executable Rust controls. Use
// wide signed intermediates, applying the u32 projection at each use.
fn oracle(repair: bool, name: &str, x: &mut [u32], y: &mut [u32], s: u32, m: u32) -> u32 {
    if x.len() > y.len() {
        return s;
    }
    #[cfg(layout_trial)]
    if name == "flowline" {
        // Sum both original columns independently, projecting only at output.
        let (mut old, mut edits) = (s as u128, 0u128);
        for (a, b) in x.iter_mut().zip(y) {
            old += *a as u128;
            edits += *b as u128;
            *a = (*a as u64 + *b as u64) as u32;
            *b = (old + edits) as u32;
        }
        return (old + edits) as u32;
    }
    #[cfg(effect_trial)]
    if name == "mark" {
        let mut count = s as u64;
        for (tag, age) in x.iter().zip(y) {
            if *tag & m != 0 {
                *age = (*age as u64 + 1) as u32;
                count += 1;
            }
        }
        return count as u32;
    }
    #[cfg(return_trial)]
    if name == "undo" {
        let mut total = s as u64;
        for (now, delta) in x.iter_mut().zip(y) {
            let prior = (*now as i64 - *delta as i64) as u32;
            *delta = *now;
            *now = prior;
            total += prior as u64;
        }
        return total as u32;
    }
    #[cfg(window_trial)]
    if name == "twist" {
        let mut sum = s as u64;
        for (a, b) in x.iter_mut().zip(y) {
            let left = *a as i64;
            let right = *b as i64;
            sum += *a as u64;
            *a = (left + right) as u32;
            *b = (left - right) as u32;
        }
        return sum as u32;
    }
    if name == "delta" {
        let mut count = s as u64;
        for (before, live) in x.iter_mut().zip(y) {
            let delta = *live as i64 - *before as i64;
            count += u64::from(*live != *before);
            let old = *before;
            *before = *live;
            *live = delta as u32;
            assert_eq!(before.wrapping_sub(*live), old);
        }
        return count as u32;
    }
    if name == "echo" {
        let mut state = s;
        for (l, r) in x.iter_mut().zip(y) {
            let (a, b) = (*l as i64, *r as i64);
            let tap = (state & m) as i64;
            *l = (a + tap) as u32;
            *r = (b - tap) as u32;
            assert_eq!(l.wrapping_add(*r), (a + b) as u32);
            state = ((state ^ (a - b) as u32) as i64 + a + b) as u32;
        }
        return state;
    }
    if name == "ribbon" {
        // Independent three-point stencil over interleaved samples.
        let (mut older, mut prev) = (s as i64 - m as i64, s as i64);
        for (l, r) in x.iter_mut().zip(y) {
            let (a, b) = (*l as i64, *r as i64);
            *l = (a - 2 * prev + older) as u32;
            *r = (b - 2 * a + prev) as u32;
            (older, prev) = (a, b);
        }
        return prev as u32;
    }
    let mut sum = s as i64;
    for j in 0..x.len() {
        let (a, b) = (x[j], y[j]);
        if repair {
            if a == 0 {
                continue;
            }
            y[j] = ((a ^ m) as i64 + b as i64) as u32;
            sum += y[j] as i64;
        } else {
            x[j] = (a as i64 + b as i64) as u32;
            y[j] = (a as i64 - b as i64) as u32;
            sum += b as i64 - a as i64;
        }
    }
    sum as u32
}

fn random(v: &mut u32) -> u32 {
    *v = v.wrapping_mul(1664525).wrapping_add(1013904223);
    *v
}

fn check(name: &str, path: &str) {
    let repair = name == "repair";
    let (g, _) = laser_ir::load_k_selection(std::path::Path::new(path)).unwrap();
    assert!(g.diagnostics.is_empty() && !g.modules[0].has_errors());
    let mut z = 301;
    let mut count = 0;
    let limit = if cfg!(frame_trial) {
        216
    } else if cfg!(group_trial) {
        64
    } else {
        21
    };
    for (a, b) in (0..=limit)
        .flat_map(|i| [(i, i), (i, i + 1), (i + 1, i)])
        .chain([(257, 257), (4096, 4100), (4096, 4095)])
    {
        for case in 0..8 {
            let mut row = |n| {
                let mut v = vec![0x375a; n + 2];
                for (i, t) in v[1..=n].iter_mut().enumerate() {
                    *t = match case {
                        0 => 0,
                        1 => u32::MAX,
                        2 => 1 << 31,
                        3 if i % 2 == 0 => 0,
                        4 if i % 7 != 0 => 0,
                        _ => random(&mut z),
                    };
                }
                v
            };
            let (x, mut y) = (row(a), row(b));
            if case == 5 && a == b {
                y.clone_from(&x);
            }
            let (s, m) = if name == "mark" && case == 1 {
                (u32::MAX, u32::MAX)
            } else if name == "mark" && case == 5 {
                (1, 0)
            } else if case == 1 {
                (u32::MAX, 0)
            } else {
                (random(&mut z), random(&mut z))
            };
            let (mut want_x, mut want_y) = (x.clone(), y.clone());
            let result = oracle(repair, name, &mut want_x[1..=a], &mut want_y[1..=b], s, m);
            if name == "ribbon" && a <= b {
                let (mut value, mut slope) = (s, m);
                for i in 1..=a {
                    for (d, expected) in [(want_x[i], x[i]), (want_y[i], y[i])] {
                        slope = slope.wrapping_add(d);
                        value = value.wrapping_add(slope);
                        assert_eq!(value, expected);
                    }
                }
                assert_eq!(value, result);
            }
            let test = |tag: &str, method: Option<Method>| {
                let (mut l, mut r) = (x.clone(), y.clone());
                let (p, q) = (&mut l[1..=a], &mut r[1..=b]);
                let v = match method {
                    None => pilot(name, &g.modules, p, q, s, m),
                    Some(f) => invoke(f, p, q, s, m),
                };
                assert!(
                    v == result && l == want_x && r == want_y,
                    "{name} {tag} {case} {a} {b} seed={s} got={v} expected={result}"
                );
            };
            test("pilot", None);
            #[cfg(return_trial)]
            if name == "delta" {
                test("flat", Some(Pair(laser_k_groups__flat_delta)));
                test("flat copy", Some(Pair(copy_flat)));
                test("brief", Some(Pair(laser_k_groups__brief_delta)));
                test("brief copy", Some(Pair(copy_brief)));
                roundtrip(&x, &y, s, a, b);
            }
            for (tag, f) in methods(repair, name) {
                test(tag, Some(f));
            }
            count += 1;
        }
    }
    println!("{name} {count} cases");
}

// Fisher-Yates on independent permutations of arms, rows and columns
// of a cyclic Latin square. Every arm occupies every position once
// per block. Rejection avoids modulo bias on the bounded draw.
fn shuffle(items: &mut [usize], state: &mut u64) {
    for i in (1..items.len()).rev() {
        let n = (i + 1) as u64;
        loop {
            *state = state.wrapping_add(0x9e3779b97f4a7c15);
            let mut z = *state;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
            z ^= z >> 31;
            if z >= n.wrapping_neg() % n {
                items.swap(i, (z % n) as usize);
                break;
            }
        }
    }
}

fn balanced(n: usize, rep: usize, id: usize) -> Vec<usize> {
    let block = rep.saturating_sub(1) / n;
    let mut seed = ((id as u64) << 32) | block as u64;
    if rep == 0 {
        seed ^= 1 << 63;
    }
    let mut perm = || {
        let mut indices: Vec<_> = (0..n).collect();
        shuffle(&mut indices, &mut seed);
        indices
    };
    let (arms, row) = (perm(), perm());
    #[cfg(not(value_trial))]
    let col = perm();
    // Williams order on an even number of arms. Also balances each
    // ordered pair of consecutive, distinct arms within a round.
    #[cfg(value_trial)]
    let col: Vec<_> = (0..n)
        .map(|i| match i {
            0 => 0,
            i if i % 2 == 1 => i.div_ceil(2),
            i => n - i / 2,
        })
        .collect();
    let r = row[rep.saturating_sub(1) % n];
    col.into_iter().map(|c| arms[(r + c) % n]).collect()
}

#[cfg(not(any(join_trial, frame_trial)))]
fn time(rounds: usize, placement: usize) {
    #[cfg(not(value_trial))]
    let (block, names) = (70, ["lift", "repair", "dense", "cluster"]);
    #[cfg(echo_trial)]
    let (block, names) = (60, ["unrolled"]);
    #[cfg(seed_trial)]
    let (block, names) = (60, ["lift", "repair", "dense", "cluster"]);
    #[cfg(all(group_trial, not(any(echo_trial, seed_trial))))]
    let (block, names) = (60, ["lift", "repair", "dense", "cluster", "ribbon", "echo"]);
    #[cfg(all(value_trial, not(group_trial)))]
    let (block, names) = (20, ["lift", "repair", "dense", "cluster", "ribbon"]);
    let calibration = cfg!(group_trial) && rounds == 12;
    assert!(calibration || rounds % block == 0);
    for rep in 0..=rounds {
        for (kind, name) in names.into_iter().enumerate() {
            let repair = matches!(name, "repair" | "dense" | "cluster");
            for (case, width) in [4096, 0, 257, 1048576].into_iter().enumerate() {
                if matches!(name, "dense" | "cluster") && case != 0 {
                    continue;
                }
                let batch = if width == 0 {
                    32768
                } else {
                    (262144 / width).max(1)
                };
                let stride = if width == 0 { 22 } else { width };
                let mut z = (if calibration { 3000 } else { 30 }) + rep as u32;
                let input = (0..stride * batch)
                    .map(|i| {
                        let a = random(&mut z);
                        match name {
                            "repair" if a >> 30 == 0 => 0,
                            "cluster" if i % 4096 < 1024 => 0,
                            "dense" | "cluster" => a.max(1),
                            _ => a,
                        }
                    })
                    .collect::<Vec<_>>();
                let dest = (0..stride * batch)
                    .map(|_| random(&mut z))
                    .collect::<Vec<_>>();
                let (mut x, mut y) = (input.clone(), dest.clone());
                #[cfg(not(group_trial))]
                let arms = methods(repair, name);
                #[cfg(group_trial)]
                let arms = timed(repair, name, width);
                let mut expected = None;
                for pos in balanced(
                    arms.len(),
                    rep,
                    placement * names.len() * 4 + kind * 4 + case,
                ) {
                    let (tag, f) = arms[pos];
                    x.copy_from_slice(&input);
                    y.copy_from_slice(&dest);
                    let mut s = 13;
                    let start = Instant::now();
                    for i in 0..batch {
                        let n = if width == 0 { i % 22 } else { width };
                        let k = i * stride;
                        s = invoke(f, &mut x[k..k + n], &mut y[k..k + n], s, 0x358fa998);
                    }
                    let ns = start.elapsed().as_nanos();
                    black_box((&x, &y, s));
                    if let Some((ref a, ref b, v)) = expected {
                        assert!(x == *a && y == *b && s == v);
                    } else {
                        expected = Some((x.clone(), y.clone(), s));
                    }
                    if rep != 0 {
                        println!("{placement},{rep},{name},{width},{tag},{batch},{ns}");
                    }
                }
            }
        }
    }
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    if args[1] == "time" {
        time(args[2].parse().unwrap(), args[3].parse().unwrap())
    } else if cfg!(layout_trial) {
        check("flowline", &args[1]);
        #[cfg(layout_trial)]
        pages(&args[1]);
    } else if cfg!(interval_trial) {
        check("twist", &args[1]);
    } else if cfg!(window_trial) {
        check("delta", &args[1]);
        check("twist", &args[2]);
    } else if cfg!(effect_trial) {
        check("delta", &args[1]);
        check("mark", &args[2]);
    } else if cfg!(return_trial) {
        check("lift", &args[1]);
        check("delta", &args[2]);
        check("undo", &args[3]);
    } else if cfg!(frame_trial) {
        check("lift", &args[1]);
        check("delta", &args[2]);
    } else if cfg!(join_trial) {
        check("lift", &args[1]);
        check("repair", &args[2]);
        check("ribbon", &args[3]);
    } else if cfg!(seed_trial) {
        check("lift", &args[1]);
        check("repair", &args[2]);
    } else if cfg!(echo_trial) {
        check("echo", &args[1]);
    } else {
        check("lift", &args[1]);
        check("repair", &args[2]);
        #[cfg(value_trial)]
        check("ribbon", &args[3]);
        #[cfg(group_trial)]
        check("echo", &args[4]);
        #[cfg(not(value_trial))]
        check("thin", &args[3]);
    }
}
