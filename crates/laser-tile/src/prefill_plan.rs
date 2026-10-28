//! Prefill-specific canonical stages; allocation and dependency checks stay shared.
use crate::layer::{Binding, Dispatch, HostPlan, Resident, Span};
use crate::prefill::{Schedule, Stage};
use crate::{Access, Result, ThreadgroupProgram};
use std::collections::{BTreeMap, BTreeSet};
pub(crate) fn bindings(p: &ThreadgroupProgram) -> Vec<Binding> {
    p.device_buffers
        .iter()
        .map(|b| {
            let unit = crate::layer_plan::unit(b.element);
            let bytes = b.shape[0] * b.shape[1] * unit;
            Binding {
                resident: b.binding.clone(),
                bytes,
                row_stride_bytes: b.shape[1] * unit,
                access: b.access,
                spans: vec![Span { offset: 0, bytes }],
            }
        })
        .collect()
}
pub(crate) fn build(schedule: Schedule) -> Result<HostPlan> {
    crate::prefill::validate_schedule(schedule)?;
    use Stage::*;
    let mut stages = vec![Norm1];
    if !schedule.fused_q4 {
        stages.push(DequantQkv);
    }
    stages.extend([Qkv, RopeCache, Attend, CastAttention]);
    if !schedule.fused_q4 {
        stages.push(DequantO);
    }
    stages.extend([O, Residual1, Norm2]);
    if !schedule.fused_q4 {
        stages.push(DequantGu);
    }
    stages.extend([Gu, Silu]);
    if !schedule.fused_q4 {
        stages.push(DequantDown);
    }
    stages.extend([Down, Residual2]);
    let mut dispatches = vec![];
    let mut sizes = BTreeMap::new();
    let mut inputs = BTreeSet::new();
    for (i, stage) in stages.into_iter().enumerate() {
        let kernel = crate::prefill_lower::kernel(stage, schedule)?;
        let bindings = bindings(&kernel);
        for b in &bindings {
            if !sizes.contains_key(&b.resident) && b.access == Access::Read {
                inputs.insert(b.resident.clone());
            }
            sizes.insert(b.resident.clone(), b.bytes);
        }
        dispatches.push(Dispatch {
            stage: crate::layer::Stage::Prefill(stage),
            kernel,
            bindings,
            after: if i == 0 { vec![] } else { vec![i - 1] },
        });
    }
    let residents = sizes
        .into_iter()
        .map(|(name, bytes)| Resident {
            allocation: name.clone(),
            offset: 0,
            bytes,
            input: if inputs.contains(&name) {
                vec![Span { offset: 0, bytes }]
            } else {
                vec![]
            },
            name,
        })
        .collect();
    Ok(HostPlan {
        schedule: crate::layer::Schedule::default(),
        prefill_schedule: Some(schedule),
        command_buffers: 1,
        cache_len: 0,
        residents,
        dispatches,
    })
}
