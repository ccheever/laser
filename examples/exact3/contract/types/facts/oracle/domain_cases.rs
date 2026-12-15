pub(crate) fn sample_intervals() {
    use crate::harvest::{input::pair, record};
    let vals = [
        Interval::top(),
        Interval::finite_any(),
        Interval::from_range(-2., 4.),
        Interval::from_range(-1., 0.),
        Interval::from_range(0., 5.),
        Interval::from_range(f64::NEG_INFINITY, 0.25),
        Interval::from_range(-0., f64::INFINITY),
        Interval::from_range(-5., -3.),
        Interval::from_range(-0.9, -0.25),
        Interval::point(-0.),
        Interval::point(0.),
        Interval::point(1.),
        Interval::point(-1.),
        Interval::point(0.5),
        Interval::point(-0.5),
        Interval::point(-0.5000000000000001),
        Interval::point(f64::from_bits(1)),
        Interval::point(-f64::from_bits(1)),
        Interval::point(4503599627370496.),
        Interval::point(4503599627370497.),
        Interval::point(67108864.),
        Interval::point(-67108865.),
        Interval::point(f64::MAX),
        Interval::point(f64::MIN),
        Interval::point(f64::INFINITY),
        Interval::point(f64::NEG_INFINITY),
        // A contradictory branch can produce an inverted range.
        Interval {
            lo: 3.,
            hi: -1.,
            not_nan: true,
        },
    ];
    let sequence = [SeqFact::Unknown, SeqFact::Empty, SeqFact::NonEmpty];
    let query = |op, x: Interval, sx: u32, y: Interval, sy: u32| {
        pair(op, (x.lo, x.hi, x.not_nan, sx), (y.lo, y.hi, y.not_nan, sy))
    };
    let output = |p: [u32; 11], i: Interval, s: u32| {
        let mut bytes = vec![];
        bytes.extend(i.lo.to_bits().to_le_bytes());
        bytes.extend(i.hi.to_bits().to_le_bytes());
        record(
            "interval",
            &p,
            "",
            "",
            "",
            "",
            i.not_nan as u32 | s << 1,
            &bytes,
        )
    };
    let show = |op, x: Interval, text: String| {
        record(
            "describe",
            &query(op, x, 0, x, 0),
            "",
            "",
            "",
            "",
            0,
            text.as_bytes(),
        )
    };
    let mut state = 91873u64;
    let mut random = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        state
    };
    for (i, &x) in vals.iter().enumerate() {
        let row = |op| query(op, x, 0, x, 0);
        for (op, v) in [
            (0, Interval::top()),
            (1, Interval::finite_any()),
            (2, Interval::point(x.lo)),
            (3, Interval::from_range(x.lo, x.hi)),
            (5, x.neg()),
            (13, x.abs_of()),
            (14, x.floor()),
            (15, x.ceil()),
            (16, x.round()),
            (17, Interval::point(domain::round_down(x.lo))),
            (18, Interval::point(domain::round_up(x.lo))),
        ] {
            output(row(op), v, 0)
        }
        record(
            "interval",
            &row(19),
            "",
            "",
            "",
            "",
            x.is_finite() as u32,
            &[],
        );
        show(0, x, x.describe());
        for k in [
            RefinementKind::Range {
                min: x.lo,
                max: x.hi,
            },
            RefinementKind::NonEmpty,
        ] {
            let mode = if matches!(k, RefinementKind::NonEmpty) {
                2
            } else {
                1
            };
            show(mode, x, describe_kind(&k));
            let v = VarFact::from_kind(&k);
            output(query(22, x, mode, x, 0), v.num, v.seq as u32)
        }
        for j in 0..11 {
            let k = if j == 0 {
                i
            } else if j == 1 {
                9
            } else if j == 2 {
                10
            } else if j == 3 {
                11
            } else if j == 4 {
                8
            } else {
                random() as usize % vals.len()
            };
            let y = vals[k];
            let row = |op| query(op, x, 0, y, 0);
            for (op, v) in [
                (4, x.join(y)),
                (6, x.add(y)),
                (7, x.sub(y)),
                (8, x.mul(y)),
                (9, x.div(y)),
                (10, x.rem(y)),
                (11, x.js_min(y)),
                (12, x.js_max(y)),
            ] {
                output(row(op), v, 0)
            }
            record("interval", &row(20), "", "", "", "", (x == y) as u32, &[]);
            let (sx, sy) = (sequence[i % 3], sequence[j % 3]);
            let joined = VarFact { num: x, seq: sx }.join(VarFact { num: y, seq: sy });
            output(
                query(24, x, sx as u32, y, sy as u32),
                joined.num,
                joined.seq as u32,
            );
        }
    }
    let x = vals[0];
    for s in sequence {
        for t in sequence {
            record(
                "interval",
                &query(21, x, s as u32, x, t as u32),
                "",
                "",
                "",
                "",
                s.join(t) as u32,
                &[],
            );
        }
    }
    for t in [Ty::Number, Ty::Bool, Ty::Unknown, Ty::String] {
        let v = VarFact::from_ty(&t);
        output(query(23, x, input_tag(&t), x, 0), v.num, v.seq as u32)
    }
    let v = VarFact::default();
    output(query(25, x, 0, x, 0), v.num, v.seq as u32);
    for (lo, hi) in [
        (3., 2.),
        (f64::NAN, 0.),
        (0., f64::NAN),
        (f64::NAN, f64::NAN),
    ] {
        let input = Interval {
            lo,
            hi,
            not_nan: true,
        };
        output(query(3, input, 0, x, 0), Interval::from_range(lo, hi), 0);
        output(query(2, input, 0, x, 0), Interval::point(lo), 0)
    }
}
fn input_tag(t: &Ty) -> u32 {
    crate::harvest::input::tag(t)
}

mod eval_cases {
    use super::*;
    include!("eval_cases.rs");
}
pub(crate) use eval_cases::sample_eval;
pub(crate) use eval_cases::sample_guards;
mod check_cases {
    use super::*;
    include!("check_cases.rs");
}
pub(crate) use check_cases::sample_checks;

pub(crate) fn sample_store() {
    use crate::harvest::{buffers, input};
    let wire = |v: VarFact| {
        let mut p = vec![];
        input::arg(&mut p, (v.num.lo, v.num.hi, v.num.not_nan, v.seq as u32));
        p
    };
    let bytes = |env: &FactEnv, keys_only: bool| {
        let mut out = vec![];
        for k in env.keys() {
            out.extend((k.len() as u32).to_le_bytes());
            out.extend(k.as_bytes());
            if !keys_only {
                for word in wire(env.get(k.as_str()).unwrap().to_owned()) {
                    out.extend(word.to_le_bytes())
                }
            }
        }
        out
    };
    let mut env = FactEnv::new();
    let mut previous = vec![];
    for (i, k) in [
        "β", "z", "a", "a\0", "a雪", "x", "", "y", "x", "a", "a", "β", "",
    ]
    .into_iter()
    .enumerate()
    {
        let n = [0., -0., 1., -2.5, f64::MAX][i % 5];
        let v = VarFact {
            num: Interval::point(n),
            seq: [SeqFact::Unknown, SeqFact::Empty, SeqFact::NonEmpty][i % 3],
        };
        let mut p = vec![1];
        p.extend(wire(v));
        for _ in 0..2 {
            env.insert(k.to_string(), v);
            let next = bytes(&env, false);
            buffers(
                "store",
                &p,
                &previous,
                k,
                "",
                &[],
                (next != previous) as u32,
                &next,
            );
            previous = next;
        }
        buffers("store", &[2], &previous, "", "", &[], 0, &bytes(&env, true));
        for query in [k, "", "z", "zz", "a", "未", "a\0", "x", "β", "a雪"] {
            let f = env.get(query);
            let present = f.is_some();
            let result = f
                .map(|f| {
                    wire(f.to_owned())
                        .into_iter()
                        .flat_map(u32::to_le_bytes)
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            buffers(
                "store",
                &[0],
                &previous,
                query,
                "",
                &[],
                present as u32,
                &result,
            );
        }
    }
}
pub(crate) use check_cases::visit_protocol;
