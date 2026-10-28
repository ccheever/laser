//! Resident exact-byte bindings and the split -> combine dependency.
use crate::attention_lower::{AttentionInstruction as A, AttentionPlan, MergeResult};
use crate::host::{Scratch, cache_dir, io_error};
use crate::lowered::{Builtin, Expression as X, IndexOp as I, Instruction as S};
use crate::*;
use std::{collections::BTreeMap, fs, process::Command};

fn plan_error(message: &str) -> Diagnostic {
    Diagnostic::new("E_ATTENTION_PLAN", message)
}
fn head_offset(stride: usize) -> X {
    X::Builtin(Builtin::ProgramId(0)).index(I::Mul, X::int(stride))
}

/// Rechecks both final programs and the materialized record dependency. The
/// writer must cover exactly one complete record per split, and the combine
/// must read exactly those records for its query head, in ascending order.
pub fn check_plan(plan: &AttentionPlan) -> Result<[CheckReport; 2]> {
    let reports = [check(&plan.split)?, check(&plan.combine)?];
    let splits = plan.split.grid[1];
    if plan.split.grid[0] != 32
        || !(1..=64).contains(&splits)
        || plan.combine.grid != [32, 1]
        || plan.record_bytes != 32 * splits * 66 * 4
        || plan.split.device_buffers.len() != 4
        || plan.combine.device_buffers.len() != 2
    {
        return Err(plan_error("invalid attention grid or record allocation"));
    }
    let partial = &plan.split.device_buffers[3];
    let input = &plan.combine.device_buffers[0];
    let output = &plan.combine.device_buffers[1];
    let q = &plan.split.device_buffers[0];
    let k = &plan.split.device_buffers[1];
    let v = &plan.split.device_buffers[2];
    if q.element != ElementType::F32
        || q.shape != [32, 64]
        || q.access != Access::Read
        || k.element != ElementType::F16
        || k.shape[1] != 64
        || !k.shape[0].is_multiple_of(8)
        || !(8..=8 * 4096).contains(&k.shape[0])
        || k.access != Access::Read
        || v.element != ElementType::F16
        || v.shape != k.shape
        || v.access != Access::Read
    {
        return Err(plan_error(
            "attention requires fp32 Q[32,64] and fp16 K/V[8*L,64] read bindings",
        ));
    }
    if partial.binding != plan.records_binding
        || input.binding != plan.records_binding
        || partial.element != ElementType::F32
        || input.element != ElementType::F32
        || partial.shape != [32, splits * 66]
        || input.shape != partial.shape
        || partial.access != Access::Write
        || input.access != Access::Read
        || partial.output_tile != Some([1, 66])
        || output.shape != [32, 64]
        || output.element != ElementType::F32
        || output.access != Access::Write
        || output.output_tile != Some([1, 64])
    {
        return Err(plan_error(
            "split and combine must bind the exact same declared fp32 records",
        ));
    }
    let destination = X::Builtin(Builtin::ProgramId(0))
        .index(I::Mul, X::int(splits))
        .index(I::Add, X::Builtin(Builtin::ProgramId(1)))
        .index(I::Mul, X::int(66));
    match plan.split.body.last() {
        Some(S::Attention(A::Merge {
            output,
            output_offset,
            result: MergeResult::Record,
            ..
        })) if output == &partial.name && *output_offset == destination => (),
        _ => {
            return Err(plan_error(
                "split must finish by publishing one complete record at (head*splits+split)*66",
            ));
        }
    }
    match plan.combine.body.as_slice() {
        [
            S::Attention(A::Merge {
                records,
                offset,
                count,
                output: target,
                output_offset,
                result: MergeResult::Normalized,
                ..
            }),
        ] if records == &input.name
            && *offset == head_offset(splits * 66)
            && *count == splits
            && target == &output.name
            && *output_offset == head_offset(64) =>
        {
            ()
        }
        _ => {
            return Err(plan_error(
                "combine must read only the declared records for its head and normalize once",
            ));
        }
    }
    let mut names = std::collections::BTreeSet::new();
    for b in plan
        .split
        .device_buffers
        .iter()
        .take(3)
        .chain(std::iter::once(output))
    {
        if b.binding == plan.records_binding || !names.insert(&b.binding) {
            return Err(plan_error(
                "external buffers and internal records must have distinct bindings",
            ));
        }
    }
    Ok(reports)
}

pub fn emit_plan(plan: &AttentionPlan) -> Result<[String; 2]> {
    check_plan(plan)?;
    Ok([emit(&plan.split)?, emit(&plan.combine)?])
}

pub fn validate_bindings(plan: &AttentionPlan, buffers: &Buffers) -> Result<()> {
    if plan.split.device_buffers.len() != 4 || plan.combine.device_buffers.len() != 2 {
        return Err(plan_error(
            "attention requires four split bindings and two combine bindings",
        ));
    }
    if buffers.len() != 4 {
        return Err(Diagnostic::new(
            "E_BINDING",
            "attention requires exactly four external bindings",
        ));
    }
    for b in plan
        .split
        .device_buffers
        .iter()
        .take(3)
        .chain(std::iter::once(&plan.combine.device_buffers[1]))
    {
        let Some(actual) = buffers.get(&b.binding) else {
            return Err(Diagnostic::new(
                "E_BINDING",
                format!("missing buffer '{}'", b.binding),
            ));
        };
        if actual.element() != b.element || actual.len() != b.shape[0] * b.shape[1] {
            return Err(Diagnostic::new(
                "E_BINDING",
                format!("{}: wrong attention binding type/length", b.binding),
            ));
        }
    }
    Ok(())
}

fn quote(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// One command buffer, two ordered dispatches, and a buffer dependency barrier.
/// All allocations have exact lengths and zero byte offsets. The internal
/// records are poisoned, remain resident, and are never supplied by the caller.
pub fn run_device(plan: &AttentionPlan, buffers: &mut Buffers) -> Result<DeviceRun> {
    let sources = emit_plan(plan)?;
    validate_bindings(plan, buffers)?;
    let driver_path = build_driver()?;
    let scratch = Scratch::new(&cache_dir())?;
    let mut declarations = Vec::new();
    let mut indices = BTreeMap::new();
    let mut files = BTreeMap::new();
    let output = &plan.combine.device_buffers[1];
    for (i, b) in plan
        .split
        .device_buffers
        .iter()
        .chain(std::iter::once(output))
        .enumerate()
    {
        let bytes = if b.binding == plan.records_binding {
            buffer_bytes(&Buffer::F32(vec![f32::NAN; plan.record_bytes / 4]))
        } else {
            buffer_bytes(&buffers[&b.binding])
        };
        let path = scratch.0.join(format!("buffer-{i}.bin"));
        fs::write(&path, &bytes).map_err(io_error)?;
        declarations.push(format!(
            "{{\"path\":{},\"bytes\":{},\"write\":{}}}",
            quote(&path.to_string_lossy()),
            bytes.len(),
            b.binding == output.binding
        ));
        indices.insert(b.binding.clone(), i);
        files.insert(b.binding.clone(), path);
    }
    let mut stages = Vec::new();
    for (i, (program, source)) in [&plan.split, &plan.combine]
        .into_iter()
        .zip(sources)
        .enumerate()
    {
        let path = scratch.0.join(format!("stage-{i}.metal"));
        fs::write(&path, source).map_err(io_error)?;
        let bindings = program
            .device_buffers
            .iter()
            .map(|b| indices[&b.binding].to_string())
            .collect::<Vec<_>>()
            .join(",");
        stages.push(format!(
            "{{\"source\":{},\"entry\":{},\"grid\":[{},{}],\"threads\":{},\"bindings\":[{}]}}",
            quote(&path.to_string_lossy()),
            quote(&program.entry),
            program.grid[0],
            program.grid[1],
            program.options.threads_per_threadgroup,
            bindings
        ));
    }
    let manifest = scratch.0.join("plan.json");
    fs::write(
        &manifest,
        format!(
            "{{\"buffers\":[{}],\"stages\":[{}]}}",
            declarations.join(","),
            stages.join(",")
        ),
    )
    .map_err(io_error)?;
    let result = Command::new(&driver_path)
        .arg("--attention-plan")
        .arg(manifest)
        .output()
        .map_err(io_error)?;
    if !result.status.success() {
        return Err(Diagnostic::new(
            "E_METAL",
            String::from_utf8_lossy(&result.stderr),
        ));
    }
    let stdout = String::from_utf8(result.stdout).map_err(io_error)?;
    let fields = stdout
        .lines()
        .filter_map(|l| l.split_once('='))
        .collect::<BTreeMap<_, _>>();
    let field = |name: &str| -> Result<f64> {
        fields
            .get(name)
            .and_then(|s| s.parse::<f64>().ok())
            .filter(|v| v.is_finite())
            .ok_or_else(|| io_error("missing GPU timestamp"))
    };
    let run = DeviceRun {
        device: fields
            .get("device")
            .ok_or_else(|| io_error("missing device name"))?
            .to_string(),
        gpu_start_seconds: field("start")?,
        gpu_end_seconds: field("end")?,
        device_seconds: field("seconds")?,
        driver_path,
    };
    if run.device_seconds < 0.0 || run.gpu_end_seconds < run.gpu_start_seconds {
        return Err(io_error("nonmonotonic GPU timestamps"));
    }
    let bytes = fs::read(&files[&output.binding]).map_err(io_error)?;
    if bytes.len() != 32 * 64 * 4 {
        return Err(io_error("wrong attention output byte length"));
    }
    let data = buffer_from_bytes(ElementType::F32, &bytes)?;
    buffers.insert(output.binding.clone(), data);
    Ok(run)
}
