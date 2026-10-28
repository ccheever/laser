use crate::layer::{Schedule, Stage};
use crate::layer_ir::LayerInstruction as A;
use crate::lowered::{Expression as X, Instruction as S};
use crate::*;
fn plan() -> layer::HostPlan {
    layer::lower(&layer::reference_ops(), Schedule::default()).unwrap()
}
#[test]
fn decode_six_checked_stages() {
    let p = plan();
    let reports = layer::check_plan(&p).unwrap();
    assert_eq!(reports.len(), 6);
    assert!(reports.iter().all(|r| r.work < 20_000_000));
    for d in &p.dispatches {
        assert!(emit(&d.kernel).unwrap().contains("kernel void"));
    }
}
#[test]
fn decode_reordered_aliasing_and_missing_edge_plans_rejected() {
    let mut p = plan();
    p.dispatches.swap(0, 1);
    p.dispatches[0].after.clear();
    p.dispatches[1].after = vec![0];
    assert_eq!(layer::check_plan(&p).unwrap_err().code, "E_LAYER_PLAN");
    let mut p = plan();
    let x = p
        .residents
        .iter()
        .find(|r| r.name == "x")
        .unwrap()
        .allocation
        .clone();
    p.residents
        .iter_mut()
        .find(|r| r.name == "resid")
        .unwrap()
        .allocation = x;
    assert_eq!(layer::check_plan(&p).unwrap_err().code, "E_LAYER_PLAN");
    let mut p = plan();
    p.dispatches[1].after.clear();
    assert_eq!(layer::check_plan(&p).unwrap_err().code, "E_LAYER_PLAN");
}
#[test]
fn decode_binding_stride_and_cache_position_are_exact() {
    let mut p = plan();
    p.cache_len -= 1;
    assert_eq!(layer::check_plan(&p).unwrap_err().code, "E_LAYER_PLAN");
    let mut p = plan();
    p.dispatches[0]
        .bindings
        .iter_mut()
        .find(|b| b.resident == "kc")
        .unwrap()
        .spans[0]
        .offset -= 128;
    assert_eq!(layer::check_plan(&p).unwrap_err().code, "E_LAYER_PLAN");
    let mut p = plan();
    p.dispatches[0].bindings[0].row_stride_bytes += 1;
    assert_eq!(layer::check_plan(&p).unwrap_err().code, "E_LAYER_PLAN");
    let mut p = plan();
    p.dispatches[0].kernel.body.pop();
    assert_eq!(layer::check_plan(&p).unwrap_err().code, "E_LAYER_PLAN");
}
#[test]
fn decode_norm_barriers_participants_and_storage_checked() {
    let p = crate::layer_lower::kernel(Stage::NormGateUp, Schedule::default()).unwrap();
    for barrier in [1, 3] {
        let mut p = p.clone();
        assert!(matches!(p.body.remove(barrier), S::Barrier));
        assert_eq!(check(&p).unwrap_err().code, "E_CHECK_RACE");
    }
    let mut bad = p.clone();
    if let S::Layer(A::NormSquares { groups, .. }) = &mut bad.body[0] {
        *groups -= 1;
    } else {
        panic!()
    }
    assert_eq!(check(&bad).unwrap_err().code, "E_CHECK_COLLECTIVE");
    let mut bad = p.clone();
    bad.threadgroup_buffers[0].element = lowered::ScalarType::U16;
    assert_eq!(check(&bad).unwrap_err().code, "E_CHECK_COLLECTIVE");
    let mut bad = p;
    let dot = bad
        .body
        .iter_mut()
        .find(|s| matches!(s, S::Layer(A::Dot { .. })))
        .unwrap();
    if let S::Layer(A::Dot { staged, .. }) = dot {
        *staged = false;
    }
    assert_eq!(check(&bad).unwrap_err().code, "E_CHECK_COLLECTIVE");
}
#[test]
fn decode_epilogues_have_checked_writers_and_full_footprints() {
    let mut p = crate::layer_lower::kernel(Stage::DownResidual, Schedule::default()).unwrap();
    if let Some(S::If { condition, .. }) = p.body.last_mut() {
        *condition = X::Int(1);
    } else {
        panic!()
    }
    assert_eq!(check(&p).unwrap_err().code, "E_CHECK_DEVICE_RACE");
    let mut p = crate::layer_lower::kernel(Stage::OutputResidual, Schedule::default()).unwrap();
    if let S::Layer(A::Dot { weight_offset, .. }) = &mut p.body[1] {
        *weight_offset = X::Int(1_000_000_000);
    } else {
        panic!()
    }
    assert_eq!(check(&p).unwrap_err().code, "E_CHECK_BOUNDS");
}
#[test]
fn decode_norm_envelope_is_only_for_its_reassociated_path() {
    let mut p = crate::layer_lower::kernel(Stage::NormGateUp, Schedule::default()).unwrap();
    let x = vec![0.25; 2048];
    let gain = vec![1.0; 2048];
    assert!(
        crate::layer_envelope::norm_budget(&p, &x, &gain)
            .unwrap()
            .iter()
            .all(|b| *b > 0.0)
    );
    p.body.clear();
    assert_eq!(
        crate::layer_envelope::norm_budget(&p, &x, &gain).unwrap(),
        vec![0.0; 2048]
    );
}
#[test]
fn decode_reference_composition_and_corrupted_output() {
    let p = plan();
    let input = crate::layer_fixture::inputs();
    let mut actual = input.clone();
    layer::interpret_layer(&layer::reference_ops(), &mut actual).unwrap();
    let a = layer::compare_layer(&p, &input, &actual).unwrap();
    assert_eq!(a.final_reference_error, 0.0);
    assert!(a.checked_elements > 1_000_000);
    // The old <0.125 assertion described a device-dependent replay budget.
    // The independent worst-case bound instead obeys the declared scale cap.
    let scale = crate::layer_reference::floats(&actual, "out")
        .unwrap()
        .iter()
        .map(|x| x.abs() as f64)
        .fold(1.0 / 1024.0, f64::max);
    assert!(a.final_composed_budget <= scale);
    if let Buffer::F32(out) = actual.get_mut("out").unwrap() {
        out[7] += 0.125;
    } else {
        panic!()
    }
    assert_eq!(
        layer::compare_layer(&p, &input, &actual).unwrap_err().code,
        "E_AGREEMENT"
    );
}
#[test]
fn decode_device_layer_and_cache_agreement() {
    if std::env::var("LASER_TILE_DEVICE").as_deref() != Ok("1") {
        return;
    }
    let p = plan();
    let input = crate::layer_fixture::inputs();
    let mut actual = input.clone();
    layer::run_device(&p, &mut actual).unwrap();
    let a = layer::compare_layer(&p, &input, &actual).unwrap();
    eprintln!("device layer agreement: {a:?}");
    if let Buffer::F32(out) = actual.get_mut("out").unwrap() {
        out[7] += 0.125;
    } else {
        panic!()
    }
    assert_eq!(
        layer::compare_layer(&p, &input, &actual).unwrap_err().code,
        "E_AGREEMENT"
    );
    if let Buffer::F16(cache) = actual.get_mut("kc").unwrap() {
        cache[0] ^= 1;
    } else {
        panic!()
    }
    assert!(
        layer::compare_layer(&p, &input, &actual)
            .unwrap_err()
            .message
            .contains("prefix bits")
    );
}
#[test]
fn decode_stack_tail_checked_and_device_agrees() {
    let p = crate::layer_lower::stack_tail();
    check(&p).unwrap();
    if std::env::var("LASER_TILE_DEVICE").as_deref() != Ok("1") {
        return;
    }
    let x = (0..2048)
        .map(|i| (i as f32 - 1024.0) / 2048.0)
        .collect::<Vec<_>>();
    let gain = vec![1.0; 2048];
    let reference = crate::layer_reference::norm(&x, &gain);
    let bounds = crate::layer_envelope::norm_budget(&p, &x, &gain).unwrap();
    let mut b = Buffers::from([
        ("x".into(), Buffer::F32(x)),
        ("gain".into(), Buffer::F32(gain)),
        ("y".into(), Buffer::F32(vec![f32::NAN; 2048])),
    ]);
    run_device(&p, &mut b).unwrap();
    let Buffer::F32(out) = &b["y"] else { panic!() };
    assert!(
        out.iter()
            .zip(reference)
            .zip(bounds)
            .all(|((&a, r), limit)| a.is_finite() && (a as f64 - r as f64).abs() <= limit)
    );
}
