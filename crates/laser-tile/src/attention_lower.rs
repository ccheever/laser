//! Split-KV schedule with explicit online state, memory footprints, and dispatches.
use crate::attention::{QUERY_HEADS, RECORD_FLOATS, dimensions, operation, output_name};
use crate::lowered::{Expression as X, IndexOp as I, Instruction as S, *};
use crate::*;

/// Register carry: q[lane], q[lane+32], maximum, exponential sum, and two
/// weighted-value coordinates. Only Step changes its online-softmax state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AttentionInstruction {
    Init {
        state: String,
        query: String,
        offset: X,
    },
    Step {
        state: String,
        keys: String,
        values: String,
        offset: X,
        steps: usize,
        stride: usize,
    },
    Publish {
        state: String,
        records: String,
        offset: X,
    },
    /// Ascending-record rescaling. All lanes in exactly `groups` SIMD groups
    /// participate; only tid < 64 owns coordinates (tid += threads for 32 lanes).
    Merge {
        records: String,
        offset: X,
        count: usize,
        output: String,
        output_offset: X,
        groups: usize,
        result: MergeResult,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MergeResult {
    Record,
    Normalized,
}

#[derive(Clone, Debug)]
pub struct AttentionPlan {
    pub split: ThreadgroupProgram,
    pub combine: ThreadgroupProgram,
    /// Internal resident storage; the caller never supplies this binding.
    pub records_binding: String,
    pub record_bytes: usize,
}

fn n(v: usize) -> X {
    X::int(v)
}
fn pid(axis: usize) -> X {
    X::Builtin(Builtin::ProgramId(axis))
}
fn add(a: X, b: X) -> X {
    a.index(I::Add, b)
}
fn mul(a: X, b: usize) -> X {
    a.index(I::Mul, n(b))
}
fn instruction(a: AttentionInstruction) -> S {
    S::Attention(a)
}
fn buffer(
    name: &str,
    binding: &str,
    element: ElementType,
    shape: [usize; 2],
    access: Access,
    output_tile: Option<[usize; 2]>,
) -> DeviceBuffer {
    DeviceBuffer {
        name: name.into(),
        binding: binding.into(),
        element,
        shape,
        access,
        output_tile,
    }
}

// @ref LLP 0010#576-build-plan — the tested split-KV schedule is a named
// primitive. No grid synchronization is implied by its threadgroup barrier.
pub fn lower(instance: &Instance, options: LoweringOptions) -> Result<AttentionPlan> {
    let a = operation(instance)?;
    let (len, splits) = dimensions(a, instance.parameters())?;
    let threads = options.threads_per_threadgroup;
    let groups = crate::attention_envelope::groups(options)?;
    let chunk = len.div_ceil(splits);
    let token_start = mul(pid(1), chunk);
    let cache_head = mul(pid(0).index(I::Div, n(4)), len);
    let consume = |count: usize| -> Vec<S> {
        let mut body = Vec::new();
        let cycles = count / groups;
        let tail = count % groups;
        let step = |skip: usize, steps: usize| {
            instruction(AttentionInstruction::Step {
                state: "att_state".into(),
                keys: "att_k".into(),
                values: "att_v".into(),
                offset: mul(
                    add(
                        cache_head.clone(),
                        add(
                            token_start.clone(),
                            add(n(skip), X::Builtin(Builtin::SimdGroupIndex)),
                        ),
                    ),
                    64,
                ),
                steps,
                stride: groups * 64,
            })
        };
        if cycles > 0 {
            body.push(step(0, cycles));
        }
        if tail > 0 {
            body.push(S::If {
                condition: X::Builtin(Builtin::SimdGroupIndex).index(I::Less, n(tail)),
                then_body: vec![step(cycles * groups, 1)],
                else_body: vec![],
            });
        }
        body
    };
    let full = len / chunk;
    let tail = len % chunk;
    let tail_body = if tail == 0 {
        vec![]
    } else {
        vec![S::If {
            condition: pid(1).index(I::Less, n(full + 1)),
            then_body: consume(tail),
            else_body: vec![],
        }]
    };
    // A host binding can use arbitrary valid names. Internal storage cannot
    // alias it, including a caller binding named attention_records.
    let mut records_binding = "attention_records".to_string();
    while instance.buffer_types().contains_key(&records_binding) {
        records_binding.push('_');
    }
    let record_shape = [QUERY_HEADS, splits * RECORD_FLOATS];
    let split = ThreadgroupProgram {
        entry: format!("tile_{}_split", instance.kernel().name),
        grid: [QUERY_HEADS, splits],
        options: LoweringOptions {
            threads_per_threadgroup: threads,
            matmul: crate::lowered::MatmulLowering::Scalar,
        },
        device_buffers: vec![
            buffer(
                "att_q",
                &a.query,
                ElementType::F32,
                [32, 64],
                Access::Read,
                None,
            ),
            buffer(
                "att_k",
                &a.kcache,
                ElementType::F16,
                [8 * len, 64],
                Access::Read,
                None,
            ),
            buffer(
                "att_v",
                &a.vcache,
                ElementType::F16,
                [8 * len, 64],
                Access::Read,
                None,
            ),
            buffer(
                "att_parts",
                &records_binding,
                ElementType::F32,
                record_shape,
                Access::Write,
                Some([1, 66]),
            ),
        ],
        threadgroup_buffers: vec![ThreadgroupBuffer {
            name: "att_local".into(),
            element: ScalarType::F32,
            len: groups * 66,
        }],
        body: vec![
            instruction(AttentionInstruction::Init {
                state: "att_state".into(),
                query: "att_q".into(),
                offset: mul(pid(0), 64),
            }),
            S::If {
                condition: pid(1).index(I::Less, n(full)),
                then_body: consume(chunk),
                else_body: tail_body,
            },
            instruction(AttentionInstruction::Publish {
                state: "att_state".into(),
                records: "att_local".into(),
                offset: mul(X::Builtin(Builtin::SimdGroupIndex), 66),
            }),
            S::Barrier,
            instruction(AttentionInstruction::Merge {
                records: "att_local".into(),
                offset: n(0),
                count: groups,
                output: "att_parts".into(),
                output_offset: mul(add(mul(pid(0), splits), pid(1)), 66),
                groups,
                result: MergeResult::Record,
            }),
        ],
    };
    let combine = ThreadgroupProgram {
        entry: format!("tile_{}_combine", instance.kernel().name),
        grid: [QUERY_HEADS, 1],
        options: LoweringOptions {
            threads_per_threadgroup: 64,
            matmul: crate::lowered::MatmulLowering::Scalar,
        },
        device_buffers: vec![
            buffer(
                "att_parts",
                &records_binding,
                ElementType::F32,
                record_shape,
                Access::Read,
                None,
            ),
            buffer(
                "att_out",
                output_name(instance),
                ElementType::F32,
                [32, 64],
                Access::Write,
                Some([1, 64]),
            ),
        ],
        threadgroup_buffers: vec![],
        body: vec![instruction(AttentionInstruction::Merge {
            records: "att_parts".into(),
            offset: mul(pid(0), splits * 66),
            count: splits,
            output: "att_out".into(),
            output_offset: mul(pid(0), 64),
            groups: 2,
            result: MergeResult::Normalized,
        })],
    };
    Ok(AttentionPlan {
        split,
        combine,
        records_binding,
        record_bytes: 32 * splits * 66 * 4,
    })
}
