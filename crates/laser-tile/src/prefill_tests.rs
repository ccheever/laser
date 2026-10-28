use crate::lowered::{Builtin, Expression as X, IndexOp as I, Instruction as S, ScalarType};
use crate::*;
#[test]
fn prefill_plans_pass_tc3() {
    for fused in [true, false] {
        for flash in [true, false] {
            let p = prefill::lower(prefill::Schedule {
                fused_q4: fused,
                flash,
                ..Default::default()
            })
            .unwrap();
            let reports = layer::check_plan(&p).unwrap();
            assert!(reports.iter().all(|r| r.work < 20_000_000));
        }
    }
}
#[test]
fn prefill_plan_rejects_cache_position_missing_edge_and_alias() {
    let p = prefill::lower(Default::default()).unwrap();
    let mut bad = p.clone();
    bad.prefill_schedule.as_mut().unwrap().bm = 0;
    assert!(layer::check_plan(&bad).is_err());
    let mut bad = p.clone();
    bad.cache_len = 1;
    assert!(layer::check_plan(&bad).is_err());
    let mut bad = p.clone();
    bad.dispatches[2].after.clear();
    assert!(layer::check_plan(&bad).is_err());
    let mut bad = p.clone();
    bad.residents[1].allocation = bad.residents[0].allocation.clone();
    assert!(layer::check_plan(&bad).is_err());
    let mut bad = p;
    let d = bad
        .dispatches
        .iter_mut()
        .find(|d| d.stage == layer::Stage::Prefill(prefill::Stage::RopeCache))
        .unwrap();
    d.bindings
        .iter_mut()
        .find(|b| b.resident == "kc")
        .unwrap()
        .spans[0]
        .offset = 128;
    assert!(layer::check_plan(&bad).is_err());
}
#[test]
fn prefill_rejects_collective_divergence() {
    for mut p in [prefill::attend_prefill_simple(), prefill::attend_prefill()] {
        p.body = vec![S::If {
            condition: X::Builtin(Builtin::SimdLaneIndex).index(I::Less, X::Int(1)),
            then_body: p.body,
            else_body: vec![],
        }];
        assert!(check(&p).is_err());
        assert!(emit(&p).is_err());
    }
    let mut p = crate::prefill_attention::lower();
    p.body = vec![S::If {
        condition: X::Builtin(Builtin::SimdGroupIndex).index(I::Less, X::Int(0)),
        then_body: p.body,
        else_body: vec![],
    }];
    assert!(
        check(&p).is_err(),
        "unreachable staging barriers must remain uniform"
    );
}
#[test]
fn prefill_rejects_malformed_scratch_and_footprints() {
    let plan = prefill::lower(prefill::Schedule {
        fused_q4: true,
        ..Default::default()
    })
    .unwrap();
    let p = plan
        .dispatches
        .iter()
        .find(|d| d.stage == layer::Stage::Prefill(prefill::Stage::Qkv))
        .unwrap()
        .kernel
        .clone();
    let mut bad = p.clone();
    bad.threadgroup_buffers[0].len -= 1;
    assert!(emit(&bad).is_err());
    let mut bad = p.clone();
    bad.threadgroup_buffers[0].element = ScalarType::F32;
    assert!(emit(&bad).is_err());
    let mut bad = p.clone();
    bad.device_buffers[0].element = ElementType::U8;
    assert!(emit(&bad).is_err());
    let mut bad = p.clone();
    bad.options.threads_per_threadgroup = 64;
    assert!(emit(&bad).is_err());
    let mut bad = p.clone();
    if let S::Prefill(a) = &mut bad.body[0]
        && let crate::prefill_ir::PrefillInstruction::Q4Matmul { result, .. } = a.as_mut()
    {
        result.origin[1] = X::Int(99999);
    }
    assert!(emit(&bad).is_err());
    let read = S::Let {
        name: "scratch_read".into(),
        ty: ScalarType::U16,
        value: X::load("pa", X::Int(0)),
    };
    let mut bad = p.clone();
    bad.body.push(read.clone());
    assert!(emit(&bad).is_err());
    let mut good = p;
    good.body.extend([S::Barrier, read]);
    assert!(check(&good).is_ok());
    let mut bad = crate::prefill_attention::lower();
    bad.threadgroup_buffers[0].len = 1;
    assert!(emit(&bad).is_err());
}
#[test]
fn prefill_budget_tracks_actual_reassociation() {
    let plan = prefill::lower(prefill::Schedule {
        fused_q4: true,
        ..Default::default()
    })
    .unwrap();
    let mut norm = plan.dispatches[0].kernel.clone();
    let x = vec![0.5; prefill::M * prefill::H];
    let gain = vec![1.0; prefill::H];
    assert!(
        crate::prefill_envelope::norm_budget(&norm, &x, &gain)
            .unwrap()
            .iter()
            .any(|&v| v > 0.0)
    );
    norm.body.clear();
    assert!(
        crate::prefill_envelope::norm_budget(&norm, &x, &gain)
            .unwrap()
            .iter()
            .all(|&v| v == 0.0)
    );
    let mut dot = plan.dispatches[1].kernel.clone();
    dot.body.clear();
    assert!(
        crate::prefill_envelope::projection_budget(&dot, &[], &[], 1, 2048, 64)
            .unwrap()
            .iter()
            .all(|&v| v == 0.0)
    );
}
#[test]
fn prefill_corrupted_output_is_rejected() {
    let r = vec![1.0, 2.0, 3.0];
    assert!(crate::prefill_envelope::compare(&r, &r, &[0.0; 3]).is_ok());
    assert!(crate::prefill_envelope::compare(&r, &[1.0, 2.125, 3.0], &[0.001; 3]).is_err());
}
#[test]
fn device_prefill_layers_and_corruption() {
    if std::env::var("LASER_TILE_DEVICE").as_deref() != Ok("1") {
        return;
    }
    use std::{fs, path::Path, process::Command};
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let scratch = crate::host::Scratch::new(&crate::host::cache_dir()).unwrap();
    let native = scratch.0.join("prefill-reference");
    let result = Command::new("xcrun")
        .args([
            "clang++",
            "-std=c++17",
            "-O3",
            "-ffp-contract=off",
            "-fobjc-arc",
        ])
        .arg(root.join("bench/tile/prefill_reference.mm"))
        .args(["-framework", "Foundation", "-framework", "Metal", "-o"])
        .arg(&native)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let fixture = scratch.0.join("fixture");
    assert!(
        Command::new(&native)
            .arg("fixture")
            .arg(&fixture)
            .status()
            .unwrap()
            .success()
    );
    let input = prefill::read_fixture(&fixture).unwrap();
    for (fused_q4, flash) in [(true, false), (false, true)] {
        let plan = prefill::lower(prefill::Schedule {
            fused_q4,
            flash,
            ..Default::default()
        })
        .unwrap();
        let mut actual = input.clone();
        layer::run_device(&plan, &mut actual).unwrap();
        let agreement = prefill::compare_layer(&plan, &input, &actual).unwrap();
        eprintln!("device prefill fused={fused_q4} flash={flash} {agreement:?}");
        let Buffer::F32(out) = actual.get_mut("out").unwrap() else {
            unreachable!()
        };
        out[17] += 0.125;
        assert!(
            prefill::compare_layer(&plan, &input, &actual).is_err(),
            "corrupted device output accepted"
        );
    }
    // Independent C++ definitions agree with Rust on every full-reference coordinate.
    let mut reference = input;
    prefill::interpret(&mut reference).unwrap();
    for name in [
        "norm1", "qkv_raw", "q", "attn", "o_raw", "resid", "norm2", "gu_raw", "ff", "down_raw",
        "out",
    ] {
        let native = buffer_from_bytes(
            ElementType::F32,
            &fs::read(fixture.join(format!("gold-{name}.f32"))).unwrap(),
        )
        .unwrap();
        assert_eq!(reference[name], native, "C++ definition mismatch: {name}");
    }
}
#[test]
fn device_prefill_attention_causal_and_half_probabilities() {
    if std::env::var("LASER_TILE_DEVICE").as_deref() != Ok("1") {
        return;
    }
    let mut q = vec![0.0; 512 * 2048];
    let mut k = vec![0; 8 * 512 * 64];
    let mut v = k.clone();
    for t in 0..512 {
        for h in 0..32 {
            q[t * 2048 + h * 64] = 8.0;
        }
        for h in 0..8 {
            k[(h * 512 + t) * 64] = f32_to_f16(if t == 0 { 0.0 } else { -11.0 });
            for d in 0..64 {
                v[(h * 512 + t) * 64 + d] = f32_to_f16(if t == 0 { 0.0 } else { 1.0 });
            }
        }
    }
    let reference = crate::prefill_reference::attention(&q, &k, &v, 512);
    for flash in [false, true] {
        let p = if flash {
            prefill::attend_prefill()
        } else {
            prefill::attend_prefill_simple()
        };
        let budget = crate::prefill_envelope::attention_budget(&q, &k, &v, flash).unwrap();
        let mut buffers = Buffers::from([
            ("q".into(), Buffer::F32(q.clone())),
            ("kc".into(), Buffer::F16(k.clone())),
            ("vc".into(), Buffer::F16(v.clone())),
            ("attn".into(), Buffer::F32(vec![f32::NAN; 512 * 2048])),
        ]);
        run_device(&p, &mut buffers).unwrap();
        let Buffer::F32(actual) = buffers.get_mut("attn").unwrap() else {
            unreachable!()
        };
        let agreement = crate::prefill_envelope::compare(&reference, actual, &budget).unwrap();
        eprintln!("prefill probability subnormals flash={flash}: {agreement:?}");
        assert!(
            actual[..2048].iter().all(|&x| x == 0.0),
            "future positions influenced first query"
        );
        actual[2048 * 511 + 31] += 0.125;
        assert!(crate::prefill_envelope::compare(&reference, actual, &budget).is_err());
    }
}
// Sol, prefill review P2: the fused Q4 projection printed a fixed 512-row
// destination, so a checked result with other row bounds clipped every store.
#[test]
fn fused_q4_destination_prints_its_checked_row_bound() {
    let plan = prefill::lower(prefill::Schedule {
        fused_q4: true,
        ..Default::default()
    })
    .unwrap();
    let mut p = plan
        .dispatches
        .iter()
        .find(|d| d.stage == layer::Stage::Prefill(prefill::Stage::Qkv))
        .unwrap()
        .kernel
        .clone();
    let S::Prefill(a) = &mut p.body[0] else {
        panic!("QKV starts with its fused projection")
    };
    let crate::prefill_ir::PrefillInstruction::Q4Matmul { result, .. } = a.as_mut() else {
        panic!("QKV starts with its fused projection")
    };
    result.bounds[0] = 1024;
    let n = result.bounds[1];
    let mut printed = String::new();
    crate::prefill_msl::instruction(&mut printed, a);
    assert!(
        printed.contains(&format!("dextents<int,2>({n},1024))")),
        "{printed}"
    );
}
