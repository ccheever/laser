//! Checked byte ranges and explicit dependency edges, independent of decode shape.
use crate::layer::{CAPACITY, LEN, Schedule, Stage};
use crate::*;
use std::collections::{BTreeMap, BTreeSet};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    pub offset: usize,
    pub bytes: usize,
}
impl Span {
    fn end(self) -> Result<usize> {
        self.offset
            .checked_add(self.bytes)
            .ok_or_else(|| bad("byte range overflow"))
    }
    fn overlaps(self, b: Self) -> bool {
        self.offset < b.offset + b.bytes && b.offset < self.offset + self.bytes
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resident {
    pub name: String,
    pub allocation: String,
    pub offset: usize,
    pub bytes: usize,
    /// Only these bytes exist before the command buffer. Cache suffix is excluded.
    pub input: Vec<Span>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Binding {
    pub resident: String,
    pub bytes: usize,
    pub row_stride_bytes: usize,
    pub access: Access,
    pub spans: Vec<Span>,
}
#[derive(Clone, Debug)]
pub struct Dispatch {
    pub stage: Stage,
    pub kernel: ThreadgroupProgram,
    pub bindings: Vec<Binding>,
    pub after: Vec<usize>,
}
#[derive(Clone, Debug)]
pub struct HostPlan {
    pub prefill_schedule: Option<crate::prefill::Schedule>,
    pub schedule: Schedule,
    pub command_buffers: usize,
    pub cache_len: usize,
    pub residents: Vec<Resident>,
    pub dispatches: Vec<Dispatch>,
}
fn bad(s: impl Into<String>) -> Diagnostic {
    Diagnostic::new("E_LAYER_PLAN", s)
}
pub(crate) fn unit(e: ElementType) -> usize {
    if e == ElementType::Q4B32 {
        18
    } else {
        crate::lowered::ScalarType::storage(e).bytes()
    }
}
fn cache_spans(len: usize, append: bool) -> Vec<Span> {
    (0..8)
        .map(|h| Span {
            offset: (h * CAPACITY + if append { len } else { 0 }) * 64 * 2,
            bytes: if append { 128 } else { len * 128 },
        })
        .collect()
}
fn bindings(stage: Stage, p: &ThreadgroupProgram) -> Vec<Binding> {
    p.device_buffers
        .iter()
        .map(|b| {
            let bytes = b.shape[0] * b.shape[1] * unit(b.element);
            let spans = if stage == Stage::NormQkv && ["kc", "vc"].contains(&b.binding.as_str()) {
                cache_spans(LEN, true)
            } else {
                vec![Span { offset: 0, bytes }]
            };
            Binding {
                resident: b.binding.clone(),
                bytes,
                row_stride_bytes: b.shape[1] * unit(b.element),
                access: b.access,
                spans,
            }
        })
        .collect()
}
pub(crate) fn build(schedule: Schedule) -> Result<HostPlan> {
    let mut dispatches = vec![];
    let mut sizes = BTreeMap::new();
    let mut inputs = BTreeSet::new();
    for (i, stage) in [
        Stage::NormQkv,
        Stage::AttentionSplit,
        Stage::AttentionCombine,
        Stage::OutputResidual,
        Stage::NormGateUp,
        Stage::DownResidual,
    ]
    .into_iter()
    .enumerate()
    {
        let kernel = crate::layer_lower::kernel(stage, schedule)?;
        let bindings = bindings(stage, &kernel);
        for b in &bindings {
            if !sizes.contains_key(&b.resident) && b.access == Access::Read {
                inputs.insert(b.resident.clone());
            }
            sizes.insert(b.resident.clone(), b.bytes);
        }
        dispatches.push(Dispatch {
            stage,
            kernel,
            bindings,
            after: if i == 0 { vec![] } else { vec![i - 1] },
        });
    }
    let residents = sizes
        .into_iter()
        .map(|(name, bytes)| {
            let input = if ["kc", "vc"].contains(&name.as_str()) {
                cache_spans(LEN, false)
            } else if inputs.contains(&name) {
                vec![Span { offset: 0, bytes }]
            } else {
                vec![]
            };
            Resident {
                allocation: name.clone(),
                name,
                offset: 0,
                bytes,
                input,
            }
        })
        .collect();
    Ok(HostPlan {
        prefill_schedule: None,
        schedule,
        command_buffers: 1,
        cache_len: LEN,
        residents,
        dispatches,
    })
}
fn covered(span: Span, mut available: Vec<Span>) -> bool {
    available.sort_by_key(|s| s.offset);
    let mut cursor = span.offset;
    for s in available {
        if s.offset > cursor {
            break;
        }
        cursor = cursor.max(s.offset + s.bytes);
        if cursor >= span.offset + span.bytes {
            return true;
        }
    }
    false
}
/// No reusable checked flag: this runs on the exact final borrow before export.
/// TC3 checks instructions; this check pins each stage's coverage/meaning, then
/// reasons about physical ranges and the dependency DAG (including input aliases).
pub fn check_plan(plan: &HostPlan) -> Result<Vec<CheckReport>> {
    if plan.prefill_schedule.is_none()
        && (plan.command_buffers != 1 || plan.cache_len != LEN || plan.dispatches.len() != 6)
    {
        return Err(bad(
            "decode requires one buffer, six stages and KV append exactly at len=1023",
        ));
    }
    let canonical = if let Some(schedule) = plan.prefill_schedule {
        crate::prefill_plan::build(schedule)?
    } else {
        build(plan.schedule)?
    };
    if plan.command_buffers != canonical.command_buffers
        || plan.cache_len != canonical.cache_len
        || plan.dispatches.len() != canonical.dispatches.len()
    {
        return Err(bad("canonical stage/cache coverage mismatch"));
    }
    if plan.residents.len() != canonical.residents.len() {
        return Err(bad("resident allocation count mismatch"));
    }
    let mut residents = BTreeMap::new();
    for r in &plan.residents {
        if residents.insert(&r.name, r).is_some() {
            return Err(bad("duplicate resident name"));
        }
        let expected = canonical
            .residents
            .iter()
            .find(|x| x.name == r.name)
            .ok_or_else(|| bad("unknown resident"))?;
        if r.bytes != expected.bytes
            || r.input != expected.input
            || r.offset != 0
            || r.allocation != r.name
        {
            return Err(bad("exact allocation/input range or alignment mismatch"));
        }
        Span {
            offset: r.offset,
            bytes: r.bytes,
        }
        .end()?;
    }
    for (i, a) in plan.residents.iter().enumerate() {
        for b in &plan.residents[i + 1..] {
            if a.allocation == b.allocation
                && (Span {
                    offset: a.offset,
                    bytes: a.bytes,
                })
                .overlaps(Span {
                    offset: b.offset,
                    bytes: b.bytes,
                })
            {
                return Err(bad("distinct resident bindings alias physical bytes"));
            }
        }
    }
    let mut reports = vec![];
    let mut ancestors: Vec<BTreeSet<usize>> = vec![];
    let mut seen = BTreeSet::new();
    for (i, d) in plan.dispatches.iter().enumerate() {
        if !seen.insert(format!("{:?}", d.stage)) {
            return Err(bad("duplicate decode stage"));
        }
        let expected = if let Stage::Prefill(stage) = d.stage {
            crate::prefill_lower::kernel(
                stage,
                plan.prefill_schedule
                    .ok_or_else(|| bad("prefill stage in decode"))?,
            )?
        } else {
            crate::layer_lower::kernel(d.stage, plan.schedule)?
        };
        let expected_bindings = if matches!(d.stage, Stage::Prefill(_)) {
            crate::prefill_plan::bindings(&expected)
        } else {
            bindings(d.stage, &expected)
        };
        if !canonical.dispatches.iter().any(|x| x.stage == d.stage)
            || d.kernel != expected
            || d.bindings != expected_bindings
        {
            return Err(bad(
                "stage instructions, footprint, byte/stride binding or append position changed",
            ));
        }
        let mut reachable = BTreeSet::new();
        for &prior in &d.after {
            if prior >= i {
                return Err(bad("dependency edge must precede its consumer"));
            }
            reachable.insert(prior);
            reachable.extend(ancestors[prior].iter().copied());
        }
        for b in &d.bindings {
            let r = residents
                .get(&b.resident)
                .ok_or_else(|| bad("unknown binding"))?;
            if b.bytes != r.bytes {
                return Err(bad("binding length mismatch"));
            }
            for span in &b.spans {
                if span.bytes == 0 || span.end()? > r.bytes {
                    return Err(bad("invalid binding footprint"));
                }
                let mut available = r.input.clone();
                for (j, previous) in plan.dispatches[..i].iter().enumerate() {
                    for pb in &previous.bindings {
                        if pb.resident != b.resident {
                            continue;
                        }
                        for ps in &pb.spans {
                            if (b.access == Access::Write || pb.access == Access::Write)
                                && span.overlaps(*ps)
                                && !reachable.contains(&j)
                            {
                                return Err(bad(
                                    "overlapping read/write or write/write lacks an ordering edge",
                                ));
                            }
                            if pb.access == Access::Write && reachable.contains(&j) {
                                available.push(*ps);
                            }
                        }
                    }
                }
                if b.access == Access::Read && !covered(*span, available) {
                    return Err(bad(format!(
                        "stage {i} reads unwritten bytes from {}",
                        b.resident
                    )));
                }
            }
        }
        reports.push(check(&d.kernel)?);
        ancestors.push(reachable);
    }
    Ok(reports)
}
