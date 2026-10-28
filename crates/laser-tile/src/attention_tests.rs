use crate::attention;
use crate::attention_lower::{AttentionInstruction as A, MergeResult};
use crate::lowered::{Builtin, Expression as X, IndexOp as I, Instruction as S};
use crate::*;

fn instance(len: usize, splits: usize) -> Instance {
    instantiate(
        &parse(include_str!("../examples/attend_decode.tile")).unwrap(),
        &Parameters::from([
            ("L".into(), len as i64),
            ("SPLITS".into(), splits as i64),
            ("D".into(), 64),
        ]),
    )
    .unwrap()
}
fn options(threads: usize) -> LoweringOptions {
    LoweringOptions {
        threads_per_threadgroup: threads,
        matmul: crate::lowered::MatmulLowering::Scalar,
    }
}
use crate::attention_fixture::corpus;

#[test]
fn attention_text_reference_and_validation() {
    let i = instance(7, 64);
    let printed = print(i.kernel());
    assert_eq!(parse(&printed).unwrap(), *i.kernel());
    let mut data = corpus(7, "uniform");
    interpret(&i, &mut data).unwrap();
    let Buffer::F32(out) = &data["out"] else {
        panic!()
    };
    let Buffer::F16(v) = &data["vc"] else {
        panic!()
    };
    for h in 0..32 {
        for d in 0..64 {
            let mut expected = 0.0f32;
            for t in 0..7 {
                expected =
                    (1.0f32 / 7.0).mul_add(f16_to_f32(v[((h / 4) * 7 + t) * 64 + d]), expected);
            }
            assert_eq!(out[h * 64 + d].to_bits(), expected.to_bits());
        }
    }
    let mut bad = i.kernel().clone();
    bad.buffers[1].element = ElementType::BF16;
    assert_eq!(
        instantiate(&bad, i.parameters()).unwrap_err().code,
        "E_ATTENTION"
    );
    assert_eq!(
        lower(&i, options(256)).unwrap_err().code,
        "E_MULTI_DISPATCH"
    );
}

#[test]
fn attention_checked_schedule_and_host_contract() {
    for len in [1, 7, 1024, 4096] {
        for splits in [1, 4, 8, 16, 32, 64] {
            let i = instance(len, splits);
            let plan = attention::lower(&i, options(256)).unwrap();
            let reports = attention::check_plan(&plan)
                .unwrap_or_else(|e| panic!("len={len} splits={splits}: {e}"));
            assert!(reports.iter().all(|r| r.work > 0));
            assert_eq!(plan.record_bytes, 32 * splits * 66 * 4);
            if len == 7 && splits == 8 {
                let source = attention::emit_plan(&plan).unwrap();
                assert!(source[0].contains("simd_sum"));
                assert!(source[0].contains("threadgroup_barrier"));
                assert!(source[1].contains("== 0.0f ? 0.0f"));
                let mut inputs = corpus(len, "uniform");
                attention::validate_bindings(&plan, &inputs).unwrap();
                inputs.insert("kc".into(), Buffer::F16(vec![0; 8 * len * 64 + 1]));
                assert_eq!(
                    attention::validate_bindings(&plan, &inputs)
                        .unwrap_err()
                        .code,
                    "E_BINDING"
                );
            }
        }
    }
}

#[test]
fn attention_rejects_two_splits_writing_one_record() {
    let i = instance(7, 8);
    let mut p = attention::lower(&i, options(256)).unwrap();
    let Some(S::Attention(A::Merge { output_offset, .. })) = p.split.body.last_mut() else {
        panic!()
    };
    *output_offset = X::Builtin(Builtin::ProgramId(0))
        .index(I::Mul, X::int(8))
        .index(
            I::Add,
            X::Builtin(Builtin::ProgramId(1)).index(I::Div, X::int(2)),
        )
        .index(I::Mul, X::int(66));
    assert_eq!(emit(&p.split).unwrap_err().code, "E_CHECK_OWNERSHIP");
    assert!(attention::emit_plan(&p).is_err());
    // Removing the ownership metadata must still reject via global write log.
    p.split.device_buffers[3].output_tile = None;
    assert_eq!(emit(&p.split).unwrap_err().code, "E_CHECK_DEVICE_RACE");
}

#[test]
fn attention_rejects_missing_barrier_bad_participants_and_undeclared_records() {
    let i = instance(7, 8);
    let good = attention::lower(&i, options(256)).unwrap();
    let mut p = good.clone();
    p.split.body.retain(|s| !matches!(s, S::Barrier));
    assert_eq!(emit(&p.split).unwrap_err().code, "E_CHECK_RACE");
    let mut p = good.clone();
    let S::Attention(A::Merge { groups, .. }) = &mut p.combine.body[0] else {
        panic!()
    };
    *groups = 1;
    assert_eq!(emit(&p.combine).unwrap_err().code, "E_CHECK_COLLECTIVE");
    let mut p = good.clone();
    let S::Attention(A::Merge { count, .. }) = &mut p.combine.body[0] else {
        panic!()
    };
    *count = 9;
    assert_eq!(emit(&p.combine).unwrap_err().code, "E_CHECK_BOUNDS");
    let mut p = good;
    let S::Attention(A::Merge { result, .. }) = &mut p.combine.body[0] else {
        panic!()
    };
    *result = MergeResult::Record;
    assert!(emit(&p.combine).is_err());
}

#[test]
fn attention_corrupted_output_and_nonfinite_rejected() {
    for kind in ["uniform", "peaked", "signed"] {
        let i = instance(1024, 8);
        let mut reference = corpus(1024, kind);
        let e = attention::envelope(&i, options(256), &reference).unwrap();
        assert!(e.absolute.iter().all(|v| *v < 0.025));
        interpret(&i, &mut reference).unwrap();
        attention::compare(&i, &reference, &reference, &e).unwrap();
        let mut corrupted = reference.clone();
        let Buffer::F32(out) = corrupted.get_mut("out").unwrap() else {
            panic!()
        };
        out[107] += 0.125;
        assert_eq!(
            attention::compare(&i, &reference, &corrupted, &e)
                .unwrap_err()
                .code,
            "E_AGREEMENT"
        );
        let Buffer::F32(out) = corrupted.get_mut("out").unwrap() else {
            panic!()
        };
        out[107] = f32::NAN;
        assert_eq!(
            attention::compare(&i, &corrupted, &corrupted, &e)
                .unwrap_err()
                .code,
            "E_AGREEMENT"
        );
    }
}

#[test]
fn device_attention_corpus() {
    if std::env::var("LASER_TILE_DEVICE").as_deref() != Ok("1") {
        return;
    }
    for len in [1, 7, 1024, 4096] {
        for kind in ["uniform", "peaked", "signed"] {
            let input = corpus(len, kind);
            let mut reference = input.clone();
            interpret(&instance(len, 8), &mut reference).unwrap();
            for splits in [1, 4, 8, 16, 32, 64] {
                for threads in [32, 64, 128, 256] {
                    let i = instance(len, splits);
                    let options = options(threads);
                    let plan = attention::lower(&i, options).unwrap();
                    let envelope = attention::envelope(&i, options, &input).unwrap();
                    let mut got = input.clone();
                    attention::run_device(&plan, &mut got).unwrap();
                    let comparison = attention::compare(&i, &reference, &got, &envelope).unwrap();
                    if len == 1024 && kind == "signed" && splits == 8 && threads == 256 {
                        let Buffer::F32(out) = got.get_mut("out").unwrap() else {
                            panic!()
                        };
                        out[107] += 0.125;
                        assert_eq!(
                            attention::compare(&i, &reference, &got, &envelope)
                                .unwrap_err()
                                .code,
                            "E_AGREEMENT"
                        );
                        println!(
                            "corrupted_device_output rejected: signed L=1024 splits=8 threads=256, coordinate 107 += 0.125"
                        );
                    }
                    println!(
                        "attention len={len} kind={kind} splits={splits} threads={threads} checked={} max_abs={:.9e} max_budget={:.9e}",
                        comparison.elements,
                        comparison.maximum_absolute_error,
                        envelope.absolute.iter().copied().fold(0.0, f64::max)
                    );
                }
            }
        }
    }
}

#[test]
fn attention_plan_rejects_unproduced_or_wrongly_bound_records() {
    let i = instance(7, 8);
    let good = attention::lower(&i, options(256)).unwrap();
    let mut p = good.clone();
    p.record_bytes += 4;
    assert_eq!(
        attention::check_plan(&p).unwrap_err().code,
        "E_ATTENTION_PLAN"
    );
    let mut p = good.clone();
    p.combine.device_buffers[0].binding = "different_records".into();
    assert_eq!(
        attention::check_plan(&p).unwrap_err().code,
        "E_ATTENTION_PLAN"
    );
    let mut p = good.clone();
    p.split.body.pop();
    assert_eq!(
        attention::check_plan(&p).unwrap_err().code,
        "E_ATTENTION_PLAN"
    );
    let mut p = good.clone();
    let S::Attention(A::Merge { count, .. }) = &mut p.combine.body[0] else {
        panic!()
    };
    *count = 7;
    assert_eq!(
        attention::check_plan(&p).unwrap_err().code,
        "E_ATTENTION_PLAN"
    );
    let input = corpus(7, "uniform");
    assert_eq!(
        comparison_envelopes(&i, &good.combine, &input)
            .unwrap_err()
            .code,
        "E_ENVELOPE"
    );
}

#[test]
fn attention_rejects_out_of_domain_parameters_and_numbers() {
    let i = instance(7, 8);
    for (name, value) in [("L", 4097), ("SPLITS", 65), ("D", 32)] {
        let mut p = i.parameters().clone();
        p.insert(name.into(), value);
        assert_eq!(instantiate(i.kernel(), &p).unwrap_err().code, "E_ATTENTION");
    }
    let mut input = corpus(7, "signed");
    let Buffer::F32(q) = input.get_mut("q").unwrap() else {
        panic!()
    };
    q[0] = f32::INFINITY;
    assert_eq!(
        attention::envelope(&i, options(256), &input)
            .unwrap_err()
            .code,
        "E_ENVELOPE"
    );
    let Buffer::F32(q) = input.get_mut("q").unwrap() else {
        panic!()
    };
    q[0] = 1e20;
    assert_eq!(
        attention::envelope(&i, options(256), &input)
            .unwrap_err()
            .code,
        "E_ENVELOPE"
    );
}

#[test]
fn device_attention_ragged_splits() {
    if std::env::var("LASER_TILE_DEVICE").as_deref() != Ok("1") {
        return;
    }
    for len in [7, 1024, 4096] {
        let input = corpus(len, "signed");
        let mut reference = input.clone();
        interpret(&instance(len, 8), &mut reference).unwrap();
        for splits in [3, 7, 31] {
            for threads in [32, 256] {
                let i = instance(len, splits);
                let opts = options(threads);
                let plan = attention::lower(&i, opts).unwrap();
                let bound = attention::envelope(&i, opts, &input).unwrap();
                let mut got = input.clone();
                attention::run_device(&plan, &mut got).unwrap();
                let c = attention::compare(&i, &reference, &got, &bound).unwrap();
                println!(
                    "ragged len={len} splits={splits} threads={threads} checked={} max_abs={:.9e}",
                    c.elements, c.maximum_absolute_error
                );
            }
        }
    }
}
