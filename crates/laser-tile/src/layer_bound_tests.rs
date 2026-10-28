use super::*;
use crate::layer::{Schedule, interpret_layer};

fn plan() -> HostPlan {
    crate::layer::lower(&reference_ops(), Schedule::default()).unwrap()
}
fn sparse_input(x: f32) -> Buffers {
    let mut b = Buffers::from([
        ("x".into(), Buffer::F32(vec![x; H])),
        ("g1".into(), Buffer::F32(vec![0.0; H])),
        ("g2".into(), Buffer::F32(vec![1.0; H])),
        (
            "trig".into(),
            Buffer::F32([vec![1.0; 32], vec![0.0; 32]].concat()),
        ),
        ("kc".into(), Buffer::F16(vec![0; 8 * CAPACITY * 64])),
        ("vc".into(), Buffer::F16(vec![0; 8 * CAPACITY * 64])),
    ]);
    for (name, rows, k) in [
        ("qkv", 3072, H),
        ("o", H, H),
        ("gu", 2 * F, H),
        ("down", H, F),
    ] {
        b.insert(
            name.into(),
            Buffer::Q4B32(vec![
                Q4Block {
                    scale: 0,
                    qs: [0x88; 16]
                };
                rows * k / 32
            ]),
        );
    }
    b
}
fn weight(b: &mut Buffers, name: &str, row: usize, col: usize, k: usize, scale: f32, nibble: u8) {
    let Buffer::Q4B32(w) = b.get_mut(name).unwrap() else {
        panic!()
    };
    let block = &mut w[row * (k / 32) + col / 32];
    block.scale = f32_to_f16(scale);
    let j = col % 32;
    if j < 16 {
        block.qs[j] = (block.qs[j] & 0xf0) | nibble;
    } else {
        block.qs[j - 16] = (block.qs[j - 16] & 0x0f) | (nibble << 4);
    }
}
fn change(b: &mut Buffers, name: &str, i: usize, delta: f32) {
    let Buffer::F32(x) = b.get_mut(name).unwrap() else {
        panic!()
    };
    x[i] += delta;
}

#[test]
fn input_bound_seed_is_independent_and_useful() {
    let p = plan();
    let input = crate::layer_fixture::inputs();
    let mut r = input.clone();
    interpret_layer(&reference_ops(), &mut r).unwrap();
    let b = bound::propagate(&p, &input, &r).unwrap();
    bound::useful(floats(&r, "out").unwrap(), &b).unwrap();
    let a = compare_layer(&p, &input, &r).unwrap();
    assert_eq!(
        a.final_composed_budget,
        b.iter().copied().fold(0.0, f64::max)
    );
    let mut shifted = r.clone();
    change(&mut shifted, "out", 0, 1e-6);
    assert_eq!(
        compare_layer(&p, &input, &shifted)
            .unwrap()
            .final_composed_budget,
        a.final_composed_budget
    );
    eprintln!(
        "input-only seed B_final={} reference_scale={}",
        a.final_composed_budget,
        floats(&r, "out")
            .unwrap()
            .iter()
            .map(|x| x.abs())
            .fold(0.0, f32::max)
    );
}

#[test]
fn sols_cancellation_and_ill_conditioned_norm_are_refused() {
    let p = plan();
    let mut input = sparse_input(0.0);
    let Buffer::F16(v) = input.get_mut("vc").unwrap() else {
        panic!()
    };
    for t in 0..LEN {
        v[t * 64] = f32_to_f16(1.0);
        v[t * 64 + 1] = f32_to_f16(1.0);
    }
    weight(&mut input, "o", 0, 0, H, 1.0, 9);
    weight(&mut input, "o", 0, 1, H, 1.0, 7);
    weight(&mut input, "gu", 0, 0, H, 1.0, 9);
    weight(&mut input, "gu", F, 0, H, 1.0, 9);
    weight(&mut input, "down", 0, 0, F, 32768.0, 10);
    let mut r = input.clone();
    interpret_layer(&reference_ops(), &mut r).unwrap();
    assert_eq!(floats(&r, "attn").unwrap()[0], 1023.0 / 1024.0);
    assert_eq!(floats(&r, "out").unwrap()[0], 0.0);
    let mut actual = r.clone();
    change(&mut actual, "resid", 0, 2.0f32.powi(-12));
    for op in &reference_ops()[6..] {
        crate::layer_reference::interpret_op(op, &mut actual).unwrap();
    }
    change(&mut actual, "out", 0, 0.125);
    let local = compare_local(&p, &input, &actual, &r).unwrap();
    assert!(local.max_local_error["resid"] < local.max_local_budget["resid"]);
    let corrupted = floats(&actual, "out").unwrap()[0];
    assert!(corrupted > 202.0 && corrupted < 204.0, "{corrupted}");
    let error = compare_layer(&p, &input, &actual).unwrap_err();
    assert_eq!(error.code, "E_ENVELOPE");
    eprintln!(
        "Sol scenario local checks accept {corrupted}; input-only refusal: {}",
        error.message
    );
    // Refusal depends only on inputs, including when every device value is gold.
    assert_eq!(
        compare_layer(&p, &input, &r).unwrap_err().code,
        "E_ENVELOPE"
    );
}

#[test]
fn well_conditioned_local_ff_corruption_fails_independent_final_check() {
    let p = plan();
    let mut input = sparse_input(1.0);
    weight(&mut input, "gu", 0, 0, H, 1.0, 9);
    weight(&mut input, "gu", F, 0, H, 1.0, 9);
    weight(&mut input, "down", 0, 0, F, 1.0, 9);
    let mut r = input.clone();
    interpret_layer(&reference_ops(), &mut r).unwrap();
    let mut actual = r.clone();
    change(&mut actual, "ff", 0, 0.00025);
    for op in &reference_ops()[9..] {
        crate::layer_reference::interpret_op(op, &mut actual).unwrap();
    }
    // RMS mean square is exactly 1; the corrupt FFN passes every original local
    // check, and the downstream device stages are exact reference replays.
    let local = compare_local(&p, &input, &actual, &r).unwrap();
    assert!(local.max_local_error["ff"] < local.max_local_budget["ff"]);
    let b = bound::propagate(&p, &input, &r).unwrap();
    assert!(b[0] < 0.00025);
    let error = compare_layer(&p, &input, &actual).unwrap_err();
    assert_eq!(error.code, "E_AGREEMENT");
    assert!(error.message.starts_with("out_composed[0]"), "{error:?}");
    eprintln!("well-conditioned corruption: {}", error.message);
}

#[test]
fn useless_and_nonfinite_final_bounds_are_refused() {
    for b in [f64::NAN, f64::INFINITY, -1.0, 1.00001] {
        assert_eq!(bound::useful(&[1.0], &[b]).unwrap_err().code, "E_ENVELOPE");
    }
    bound::useful(&[0.0], &[1.0 / 1024.0]).unwrap();
    assert!(bound::useful(&[0.0], &[1.0 / 512.0]).is_err());
    assert!(bound::useful(&[f32::INFINITY], &[0.0]).is_err());
}

#[test]
fn finite_input_with_overflowing_norm_sum_refuses_automatic_envelope() {
    let p = plan();
    let input = sparse_input(1e20);
    let mut r = input.clone();
    interpret_layer(&reference_ops(), &mut r).unwrap();
    // The fp32 reference sum overflows before its reciprocal becomes zero;
    // matching finite outputs do not excuse an unbounded arithmetic path.
    let error = compare_layer(&p, &input, &r).unwrap_err();
    assert_eq!(error.code, "E_ENVELOPE");
    assert!(error.message.contains("norm sum may overflow"));
}

// Grok's review counterexample: no norm conditioning is needed. Attention
// off by its whole local allowance, amplified through O, passed every local
// check and the old replay-composed final check.
#[test]
fn groks_attention_within_envelope_amplified_through_o_is_not_accepted() {
    let p = plan();
    let mut input = sparse_input(0.0);
    let Buffer::F16(v) = input.get_mut("vc").unwrap() else {
        panic!()
    };
    v[0] = f32_to_f16(1.0);
    for col in 0..256 {
        weight(&mut input, "o", 0, col, H, 0.5 / 7.0, 15);
    }
    let mut r = input.clone();
    interpret_layer(&reference_ops(), &mut r).unwrap();
    let gold = compare_local(&p, &input, &r, &r).unwrap();
    let allowance = 0.99 * gold.max_local_budget["attn"] as f32;
    let mut actual = r.clone();
    for i in 0..256 {
        change(&mut actual, "attn", i, allowance);
    }
    for op in &reference_ops()[4..] {
        crate::layer_reference::interpret_op(op, &mut actual).unwrap();
    }
    let local = compare_local(&p, &input, &actual, &r).unwrap();
    assert!(local.max_local_error["attn"] <= local.max_local_budget["attn"]);
    let wrong = floats(&actual, "out").unwrap()[0];
    let right = floats(&r, "out").unwrap()[0];
    assert!(
        (wrong - right).abs() > 10.0 * right.abs(),
        "{wrong} vs {right}"
    );
    let code = compare_layer(&p, &input, &actual).unwrap_err().code;
    eprintln!("Grok scenario: out {wrong} vs reference {right}; {code}");
    assert!(code == "E_ENVELOPE" || code == "E_AGREEMENT", "{code}");
}
