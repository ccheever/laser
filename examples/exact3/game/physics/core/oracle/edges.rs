// Reuse the buffers exactly as the transport does. Keep the Rust reference independent.
use exact_game_math::Vec3;
use exact_game_physics_core::{math, query::request::Request, Batches, Query};
use std::panic::{catch_unwind, AssertUnwindSafe};
include!(concat!(env!("S"), "/abi/pc.rs"));

type Row = (usize, [Option<usize>; 2]);
fn sequence(calls: Vec<(usize, Vec<Row>)>) -> bool {
    let mut rust = Batches::default();
    let mut state = pc_batches_new().unwrap();
    let (mut tmp, mut out) = (vec![], vec![]);
    for (bodies, rows) in calls {
        let b = bodies as u32;
        let n = rows.len() as u32;
        let mut input = vec![];
        for &(row, pair) in &rows {
            input.push(row as u32);
            input.extend(pair.map(|e| e.map_or(u32::MAX, |v| v as u32)));
        }
        tmp.resize(pc_batch_scratch(b, n).unwrap() as usize, 0);
        out.resize(pc_batch_storage(n).unwrap() as usize, 0);
        let panics =
            catch_unwind(AssertUnwindSafe(|| rust.colour(bodies, rows.into_iter()))).is_err();
        let code = pc_colour(false, b, n, &input, &mut tmp, &mut out).unwrap();
        if panics {
            assert_eq!(code, 3);
            return true;
        }
        assert_eq!(code, 0);
        state = pc_batch_publish(&state, b, n, &out).unwrap();
        assert_eq!(rust.len(), state.count as usize);
        assert_eq!(rust.work(), state.work);
        assert_eq!(
            rust.held_bytes(),
            pc_batch_bytes(&state, 8).unwrap() as usize
        );
        let order: Vec<usize> = out[3..3 + n as usize].iter().map(|&v| v as usize).collect();
        assert_eq!(rust.order(), order);
        for i in 0..state.count {
            let range = pc_batch_range(&state, &out, i).unwrap();
            assert_eq!(
                rust.batch(i as usize),
                &order[(range >> 32) as usize..range as u32 as usize]
            );
        }
    }
    false
}
fn zeros() {
    let z = Vec3::ZERO;
    let neg = Vec3::new(-0., -0., -0.);
    let v = |a: Vec3| GMV3 {
        x: a.x,
        y: a.y,
        z: a.z,
    };
    for (kind, a, b, d) in [
        (4, neg, z, 0.),
        (2, Vec3::new(-0., 1., -0.), z, 0.),
        (0, Vec3::new(-0., -0., 0.), Vec3::X, 2.),
    ] {
        let q = match kind {
            4 => Query::OverlapRegion { min: a, max: b },
            2 => Query::OverlapPoint(a),
            _ => Query::Ray {
                origin: a,
                direction: b,
                max_distance: d,
            },
        };
        let r = Request::new(q, false, |_, _| unreachable!())
            .unwrap()
            .bounds;
        let k = pc_request_new(kind, v(a), v(b), d, false, &[], &mut [0; 245]).unwrap();
        assert_eq!(k.status, 0);
        for (expected, got) in [(r.min, k.lo), (r.max, k.hi)] {
            assert_eq!(
                [expected.x, expected.y, expected.z].map(f32::to_bits),
                [got.x, got.y, got.z].map(f32::to_bits)
            );
        }
    }
}
// Do not let constant folding select the result of a signed-zero tie.
// Keep the same operand order and runtime inputs as the solver.
fn bias() {
    let tiny = f32::from_bits(1);
    for input in [
        (0., -1., 1.297, tiny, tiny, 1.213, f32::INFINITY),
        (-0., 0., 0., 1., 1., 0., 1.),
        (0., -1., 1., 1., 1., 0., 1.),
    ] {
        let (raw,cap,held,mass,decay,speed,rest) = std::hint::black_box(input);
        for swept in [false,true] {
            let rust = math::contact_bias(raw,cap,held,mass,decay,speed,(rest,swept));
            let k = pc_contact_bias(raw,cap,held,mass,decay,speed,rest,swept).unwrap();
            assert_eq!(rust.to_bits(), k.to_bits(), "bias {input:?}, swept {swept}");
        }
    }
}
#[inline(never)]
fn extrema(a: f32, b: f32) -> (u32,u32) {
    (a.min(b).to_bits(), a.max(b).to_bits())
}
fn probe() {
    for a in [0.0f32,-0.] {
        for b in [0.0f32,-0.] {
            let (lo,hi) = extrema(std::hint::black_box(a),std::hint::black_box(b));
            println!("{} {} {lo} {hi}", a.to_bits(), b.to_bits());
        }
    }
}
fn requests() -> usize {
    use exact_game_physics_core::StepError;
    let mut x = 0xecbbcafff12343b1u64;
    let mut sample = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        let bits = match x % 12 {
            0 | 1 => 0,
            2 | 3 => 0x80000000,
            4 => 1,
            5 => 0x7f800000,
            6 => 0x7f7fffff,
            7 => 0x3f800000,
            _ => x as u32,
        };
        f32::from_bits(bits)
    };
    let v = |a: Vec3| GMV3 {
        x: a.x,
        y: a.y,
        z: a.z,
    };
    let mut accepted = 0;
    for i in 0..1_000_000 {
        let planar = i % 3 == 0;
        let kind = [0, 2, 4, 5][i % 4];
        let a = Vec3::new(sample(), sample(), sample());
        let b = Vec3::new(sample(), sample(), sample());
        let d = sample();
        let q = match kind {
            4 => Query::OverlapRegion { min: a, max: b },
            2 => Query::OverlapPoint(a),
            5 => Query::Nearest {
                point: a,
                max_distance: d,
            },
            _ => Query::Ray {
                origin: a,
                direction: b,
                max_distance: d,
            },
        };
        let rust = Request::new(q, planar, |_, _| unreachable!());
        let k = pc_request_new(kind, v(a), v(b), d, planar, &[], &mut [0; 245]).unwrap();
        match rust {
            Ok(r) => {
                assert_eq!(k.status, 0, "{i} {q:?}");
                for (expected, got) in [(r.bounds.min, k.lo), (r.bounds.max, k.hi)] {
                    assert_eq!(
                        [expected.x, expected.y, expected.z].map(f32::to_bits),
                        [got.x, got.y, got.z].map(f32::to_bits),
                        "{i} {q:?}"
                    );
                }
                accepted += 1;
            }
            Err(StepError::Invalid(label)) => {
                assert_ne!(k.status, 0);
                assert_eq!(
                    label,
                    [
                        "",
                        "query coordinates",
                        "query maximum distance",
                        "ray direction",
                        "query region",
                        "query segment length",
                        "query bounds"
                    ][k.status as usize]
                );
            }
            Err(e) => panic!("unexpected error {e:?}"),
        }
    }
    accepted
}
fn quaternions() -> usize {
    use exact_game_math::Quat;
    let tiny = f32::from_bits(1);
    let pool = [
        0.,
        -0.,
        1.,
        -1.,
        0.6,
        -0.6,
        0.8,
        -0.8,
        tiny,
        -tiny,
        f32::MAX,
        f32::NAN,
        f32::INFINITY,
    ];
    let mut count = 0;
    for w in pool {
        for x in pool {
            for y in pool {
                for z in pool {
                    let raw = [x, y, z, w].map(f32::to_bits);
                    let mut out = [0; 4];
                    let status = pc_math(4, &raw, &mut out).unwrap();
                    match math::canonical_quat(Quat { x, y, z, w }) {
                        Ok(q) => {
                            assert_eq!(status, 0, "{raw:?}");
                            assert_eq!([q.x, q.y, q.z, q.w].map(f32::to_bits), out, "{raw:?}");
                        }
                        Err(exact_game_physics_core::StepError::Invalid("quaternion")) => {
                            assert_eq!(status, 2)
                        }
                        Err(e) => panic!("unexpected {e:?}"),
                    }
                    count += 1;
                }
            }
        }
    }
    count
}
fn main() {
    probe();
    let chain = |n| (0..n).map(|i| (i, [Some(0), None])).collect::<Vec<_>>();
    let dup = |n| vec![(0, [None, None]); n];
    let results = [
        catch_unwind(zeros),
        catch_unwind(bias),
        catch_unwind(|| assert!(!sequence(vec![(2, chain(2)), (2, dup(2))]))),
        catch_unwind(|| assert!(!sequence(vec![(1, chain(5)), (6, dup(4))]))),
    ];
    assert!(results.iter().all(Result::is_ok));
    let mut x = 0x1b038ea87a66ab11u64;
    let mut pick = |n| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x as usize % n
    };
    let mut refused = 0;
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let result = catch_unwind(AssertUnwindSafe(|| {
        assert!(sequence(vec![(1, vec![(0, [Some(0), None]); 2])]));
        for _ in 0..20_000 {
            let mut calls = vec![];
            for _ in 0..3 {
                let b = pick(7);
                let n = pick(8);
                let mut rows = vec![];
                for _ in 0..n {
                    let pair = [pick(b + 1), pick(b + 1)].map(|i| (i < b).then_some(i));
                    rows.push((pick(n), pair));
                }
                calls.push((b, rows));
            }
            refused += sequence(calls) as usize;
        }
    }));
    std::panic::set_hook(hook);
    if let Err(err) = result {
        panic!(
            "batch differential failed: {err:?} {:?}",
            err.downcast_ref::<String>()
        );
    }
    assert!(refused > 0 && refused < 20_000);
    println!("20000 {refused} 1000000 {} {}", requests(), quaternions());
}
