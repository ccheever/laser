//! One resident allocation set and one command buffer; exported after rechecking.
use crate::host::{Scratch, cache_dir, io_error};
use crate::layer::{HostPlan, check_plan};
use crate::*;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::Command,
};
fn quote(s: &str) -> String {
    format!(
        "\"{}\"",
        s.replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n")
            .replace('\r', "\\r")
            .replace('\t', "\\t")
    )
}
fn types(plan: &HostPlan) -> BTreeMap<String, ElementType> {
    plan.dispatches
        .iter()
        .flat_map(|d| {
            d.kernel
                .device_buffers
                .iter()
                .map(|b| (b.binding.clone(), b.element))
        })
        .collect()
}
/// Persist a reviewable manifest, checked MSL, and exact resident images. The
/// runner accepts the manifest as a trusted compiler artifact, like emitted MSL.
pub fn export(plan: &HostPlan, buffers: &Buffers, directory: &Path) -> Result<PathBuf> {
    check_plan(plan)?;
    fs::create_dir_all(directory).map_err(io_error)?;
    let directory = fs::canonicalize(directory).map_err(io_error)?;
    let types = types(plan);
    let mut declarations = vec![];
    let mut slots = BTreeMap::new();
    for (i, r) in plan.residents.iter().enumerate() {
        let element = types[&r.name];
        let len = r.bytes / crate::layer_plan::unit(element);
        let initial = if let Some(b) = buffers.get(&r.name) {
            if b.element() != element || b.len() != len {
                return Err(Diagnostic::new(
                    "E_BINDING",
                    format!("wrong exact resident type/bytes: {}", r.name),
                ));
            }
            b.clone()
        } else if !r.input.is_empty() {
            return Err(Diagnostic::new(
                "E_BINDING",
                format!("missing layer input {}", r.name),
            ));
        } else if element == ElementType::F32 {
            Buffer::F32(vec![f32::NAN; len])
        } else {
            Buffer::zeros(element, len)
        };
        let path = directory.join(format!("{}.bin", r.name));
        fs::write(&path, buffer_bytes(&initial)).map_err(io_error)?;
        let written = plan.dispatches.iter().any(|d| {
            d.bindings
                .iter()
                .any(|b| b.resident == r.name && b.access == Access::Write)
        });
        declarations.push(format!(
            "{{\"name\":{},\"path\":{},\"bytes\":{},\"write\":{written}}}",
            quote(&r.name),
            quote(&path.to_string_lossy()),
            r.bytes
        ));
        slots.insert(&r.name, i);
    }
    let mut stages = vec![];
    for (i, d) in plan.dispatches.iter().enumerate() {
        let path = directory.join(format!("stage-{i}.metal"));
        fs::write(&path, emit(&d.kernel)?).map_err(io_error)?;
        let bindings=d.bindings.iter().map(|b|format!("{{\"slot\":{},\"offset\":0,\"bytes\":{},\"stride\":{},\"access\":{},\"spans\":[{}]}}",slots[&b.resident],b.bytes,b.row_stride_bytes,quote(if b.access==Access::Read {"read"}else{"write"}),b.spans.iter().map(|s|format!("[{},{}]",s.offset,s.bytes)).collect::<Vec<_>>().join(","))).collect::<Vec<_>>().join(",");
        stages.push(format!("{{\"source\":{},\"entry\":{},\"grid\":[{},{}],\"threads\":{},\"bindings\":[{}],\"after\":[{}]}}",quote(&path.to_string_lossy()),quote(&d.kernel.entry),d.kernel.grid[0],d.kernel.grid[1],d.kernel.options.threads_per_threadgroup,bindings,d.after.iter().map(|i|i.to_string()).collect::<Vec<_>>().join(",")));
    }
    let tail = crate::layer_lower::stack_tail();
    let tail_source = directory.join("stack-tail.metal");
    fs::write(&tail_source, emit(&tail)?).map_err(io_error)?;
    let overhead = format!(
        "{{\"source\":{},\"entry\":\"layer_stack_tail\",\"threads\":256,\"input\":{},\"gain\":{},\"bytes\":8192}}",
        quote(&tail_source.to_string_lossy()),
        slots[&"out".to_string()],
        slots[&"g1".to_string()]
    );
    let manifest = directory.join("plan.json");
    fs::write(&manifest,format!("{{\"command_buffers\":1,\"cache_len\":{},\"buffers\":[{}],\"stages\":[{}],\"overhead\":{overhead}}}\n",plan.cache_len,declarations.join(","),stages.join(","))).map_err(io_error)?;
    Ok(manifest)
}
pub fn build_driver() -> Result<PathBuf> {
    if !cfg!(target_os = "macos") {
        return Err(Diagnostic::new(
            "E_DEVICE_UNAVAILABLE",
            "Metal requires macOS",
        ));
    }
    let source = include_str!("layer_driver.mm");
    let hash = source.bytes().fold(0xcbf29ce484222325u64, |a, b| {
        (a ^ u64::from(b)).wrapping_mul(0x100000001b3)
    });
    let cache = cache_dir();
    let output = cache.join(format!("layer-driver-{hash:016x}"));
    if output.is_file() {
        return Ok(output);
    }
    let scratch = Scratch::new(&cache)?;
    let src = scratch.0.join("driver.mm");
    let bin = scratch.0.join("driver");
    fs::write(&src, source).map_err(io_error)?;
    let r = Command::new("xcrun")
        .args([
            "clang++",
            "-std=c++17",
            "-O3",
            "-ffp-contract=off",
            "-fobjc-arc",
            "-framework",
            "Metal",
            "-framework",
            "Foundation",
        ])
        .arg(src)
        .arg("-o")
        .arg(&bin)
        .output()
        .map_err(io_error)?;
    if !r.status.success() {
        return Err(Diagnostic::new(
            "E_DRIVER_BUILD",
            String::from_utf8_lossy(&r.stderr),
        ));
    }
    fs::rename(bin, &output).map_err(io_error)?;
    Ok(output)
}
pub fn run_device(plan: &HostPlan, buffers: &mut Buffers) -> Result<String> {
    let scratch = Scratch::new(&cache_dir())?;
    let manifest = export(plan, buffers, &scratch.0)?;
    let driver = build_driver()?;
    let r = Command::new(driver)
        .arg(manifest)
        .arg("validate")
        .output()
        .map_err(io_error)?;
    if !r.status.success() {
        return Err(Diagnostic::new(
            "E_METAL",
            String::from_utf8_lossy(&r.stderr),
        ));
    }
    let types = types(plan);
    for r in &plan.residents {
        let path = scratch.0.join(format!("{}.bin", r.name));
        let data = fs::read(path).map_err(io_error)?;
        if data.len() != r.bytes {
            return Err(io_error("device changed exact byte length"));
        }
        buffers.insert(r.name.clone(), buffer_from_bytes(types[&r.name], &data)?);
    }
    String::from_utf8(r.stdout).map_err(io_error)
}
