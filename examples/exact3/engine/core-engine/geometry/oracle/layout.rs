use exact_core::layout_seam::LayoutEnv;
use exact_core_layout::math::{CalcId, CalcValue, LengthValue, MathOp};
use std::io::Write;

fn log_layout(value: serde_json::Value) {
    let mut out = std::fs::OpenOptions::new().append(true).create(true)
        .open(std::env::var("CE_LAYOUT").unwrap()).unwrap();
    writeln!(out, "{}", value).unwrap();
}

fn keyboard(src: &str) -> Result<exact_plan::Plan, contract::CompileError> {
    let result = contract::compile(src);
    let error = result.as_ref().err().unwrap();
    log_layout(serde_json::json!(["keyboard", src, error.id, error.message]));
    result
}

fn observe_math(ops: &[MathOp], root: u16, env: &LayoutEnv, signed: bool,
                intern: &mut dyn FnMut(CalcValue) -> CalcId) -> Option<LengthValue> {
    use exact_core_layout::math::MathOp::*;
    let result = exact_core_layout::math::eval_ops(ops, root, env, signed, intern);
    let mut words = vec![root as u32, signed as u32];
    words.extend(env.safe_area.map(f32::to_bits));
    let fold = &env.fold;
    words.extend([fold.cols as u32, fold.rows as u32, fold.segment_count as u32]);
    for s in &fold.segments {
        words.extend([s.x, s.y, s.width, s.height].map(f32::to_bits));
    }
    for &op in ops {
        let row = match op {
            Env(e, v) => [1, e as _, v.to_bits(), 0, 0],
            EnvInset(e) => [1, e as _, 0, 0, 0],
            Segment(v, x, y) => [2, v as _, x as _, y as _, 0],
            SegmentPlus(v, x, y, p) => [2, v as _, x as _, y as _, p.to_bits()],
            Px(v) | Number(v) => [3, v.to_bits() as u32, (v.to_bits() >> 32) as u32, 0, 0],
            Negate(i) => [4, i as _, 0, 0, 0],
            Sum(i, n) => [5, i as _, n as _, 0, 0],
            Product(i, n) => [6, i as _, n as _, 0, 0],
            Points(v) => [7, v.to_bits(), 0, 0, 0],
            other => panic!("missing layout transport {other:?}"),
        };
        words.extend(row);
    }
    let output = match &result {
        Some(LengthValue::Px(x)) => (1u64 << 32) | u64::from(x.to_bits()),
        None => 0,
        other => panic!("unexpected length {other:?}"),
    };
    log_layout(serde_json::json!(["math", words, output]));
    result
}

#[test]
fn more_layout_boundaries() {
    use exact_core::layout_seam::{SegmentRect, ViewportFold};
    use MathOp::*;
    for (tag, event) in [("main", "keyboardgeometrychange"), ("column", "press")] {
        let src = format!("component App:\n  action ping():\n    let x = 1\n  view:\n    {tag} {event}=ping\n");
        let result = contract::compile(&src);
        if event == "press" {
            let error = result.err().unwrap();
            assert_eq!(error.id, "lower-press-not-control");
            log_layout(serde_json::json!(["keyboard", src, error.id, error.message]));
        } else {
            result.unwrap();
            log_layout(serde_json::json!(["keyboard", src, "", ""]));
        }
    }
    let mut env = LayoutEnv {
        safe_area: [1., 2., 4., 8.],
        fold: ViewportFold {
            cols: 2, rows: 2, segment_count: 4, separating: true, posture: 1,
            segments: std::array::from_fn(|i| SegmentRect::new(1.+i as f32, 3., 12., 15.)),
            ..Default::default()
        },
        ..Default::default()
    };
    let record = |env: &LayoutEnv, ops: &[MathOp], signed| {
        observe_math(ops, (ops.len() - 1) as u16, env, signed, &mut |_| CalcId(0));
    };
    for edge in 0..=4 {
        record(&env, &[Env(edge, -2.)], true);
    }
    for var in 0..=6 {
        record(&env, &[SegmentPlus(var, 1, 1, 3.)], true);
    }
    for (x,y) in [(0,1), (1,0), (2,0), (0,2)] {
        record(&env, &[Segment(3, x, y)], true);
    }
    env.fold.segment_count = 3;
    record(&env, &[Segment(1, 1, 1)], true);
    for value in [-0., -33554432., -1e20, 1e20, 0.1, f32::NAN] {
        record(&env, &[Env(1, value)], true);
    }
    record(&env, &[Env(1, -32.)], false);
    record(&env, &[Px(3.125), Number(2.), Product(0, 2)], true);
    record(&env, &[Px(12.), Negate(0), EnvInset(1), Sum(1, 2)], true);
    let mut seed = 1245u32;
    for _ in 0..32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        record(&env, &[Env((seed & 3) as u8, f32::from_bits(seed))], seed & 8 != 0);
    }
}
