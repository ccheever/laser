//! Checked program -> exact resident bindings -> bounded Metal child process.
use crate::host::{Scratch, cache_dir};
use crate::tune::{Device, Program};
use crate::tune_io::{driver_hash, io_error, object};
use crate::*;
use laser_core::Json;
use std::{
    collections::BTreeMap,
    fs::{self, File},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

pub(crate) struct MetalDevice;

fn build() -> Result<PathBuf> {
    if !cfg!(target_os = "macos") {
        return Err(Diagnostic::new(
            "E_DEVICE_UNAVAILABLE",
            "Metal requires macOS",
        ));
    }
    let cache = cache_dir();
    let binary = cache.join(format!("tune-driver-{}", driver_hash()));
    if binary.is_file() {
        return Ok(binary);
    }
    let scratch = Scratch::new(&cache)?;
    let source = scratch.0.join("driver.m");
    let output = scratch.0.join("driver");
    fs::write(&source, include_bytes!("tune_driver.m")).map_err(io_error)?;
    let result = Command::new("xcrun")
        .args([
            "clang",
            "-fobjc-arc",
            "-O2",
            "-framework",
            "Metal",
            "-framework",
            "Foundation",
        ])
        .arg(&source)
        .arg("-o")
        .arg(&output)
        .output()
        .map_err(io_error)?;
    if !result.status.success() {
        return Err(Diagnostic::new(
            "E_DRIVER_BUILD",
            String::from_utf8_lossy(&result.stderr),
        ));
    }
    fs::rename(output, &binary).map_err(io_error)?;
    Ok(binary)
}

// Redirect to files so a full stderr pipe cannot stall the timeout watchdog.
// Only this child PID is killed, and only when its own deadline expires.
fn bounded_output(command: &mut Command, scratch: &Path, timeout: Duration) -> Result<String> {
    let stdout = scratch.join("stdout");
    let stderr = scratch.join("stderr");
    command.stdout(Stdio::from(File::create(&stdout).map_err(io_error)?));
    command.stderr(Stdio::from(File::create(&stderr).map_err(io_error)?));
    let mut child = command.spawn().map_err(io_error)?;
    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().map_err(io_error)? {
            break status;
        }
        if start.elapsed() >= timeout {
            let _ = child.kill();
            let _ = child.wait();
            return Err(Diagnostic::new(
                "E_TUNE_TIMEOUT",
                "Metal child exceeded its time budget",
            ));
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    if !status.success() {
        return Err(Diagnostic::new(
            "E_METAL",
            fs::read_to_string(stderr).map_err(io_error)?,
        ));
    }
    fs::read_to_string(stdout).map_err(io_error)
}

impl Device for MetalDevice {
    fn execute(
        &mut self,
        program: &Program,
        buffers: &mut Buffers,
        runs: usize,
        timeout: Duration,
    ) -> Result<DeviceBenchmark> {
        let start = Instant::now();
        let sources = program.sources()?;
        match program {
            Program::Single(p) => validate_device_bindings(p, buffers)?,
            Program::Attention(p) => attention::validate_bindings(p, buffers)?,
        }
        let binary = build()?;
        let scratch = Scratch::new(&cache_dir())?;
        let mut declarations = Vec::new();
        let mut indices = BTreeMap::new();
        let mut files = BTreeMap::new();
        for stage in program.stages() {
            for b in &stage.device_buffers {
                if indices.contains_key(&b.binding) {
                    continue;
                }
                let internal =
                    matches!(program,Program::Attention(p) if b.binding==p.records_binding);
                let bytes = if internal {
                    buffer_bytes(&Buffer::F32(vec![f32::NAN; b.shape[0] * b.shape[1]]))
                } else {
                    buffer_bytes(&buffers[&b.binding])
                };
                let i = indices.len();
                let path = scratch.0.join(format!("buffer-{i}.bin"));
                fs::write(&path, &bytes).map_err(io_error)?;
                let write = b.access == Access::Write && !internal;
                declarations.push(object([
                    ("path", path.to_string_lossy().to_string().into()),
                    ("bytes", bytes.len().into()),
                    ("write", write.into()),
                ]));
                if write {
                    files.insert(b.binding.clone(), (path, b.element, bytes.len()));
                }
                indices.insert(b.binding.clone(), i);
            }
        }
        let mut stages = Vec::new();
        for (i, (p, source)) in program.stages().into_iter().zip(sources).enumerate() {
            let path = scratch.0.join(format!("stage-{i}.metal"));
            fs::write(&path, source).map_err(io_error)?;
            stages.push(object([
                ("source", path.to_string_lossy().to_string().into()),
                ("entry", p.entry.clone().into()),
                (
                    "grid",
                    p.grid
                        .iter()
                        .map(|v| Json::from(*v))
                        .collect::<Vec<_>>()
                        .into(),
                ),
                ("threads", p.options.threads_per_threadgroup.into()),
                (
                    "bindings",
                    p.device_buffers
                        .iter()
                        .map(|b| Json::from(indices[&b.binding]))
                        .collect::<Vec<_>>()
                        .into(),
                ),
            ]));
        }
        let manifest = scratch.0.join("plan.json");
        fs::write(
            &manifest,
            object([("buffers", declarations.into()), ("stages", stages.into())])
                .to_string_compact(),
        )
        .map_err(io_error)?;
        let remaining = timeout.checked_sub(start.elapsed()).ok_or_else(|| {
            Diagnostic::new(
                "E_TUNE_TIMEOUT",
                "pre-dispatch work exhausted candidate budget",
            )
        })?;
        let stdout = bounded_output(
            Command::new(&binary).arg(&manifest).arg(runs.to_string()),
            &scratch.0,
            remaining,
        )?;
        let fields = stdout
            .lines()
            .filter_map(|l| l.split_once('='))
            .collect::<BTreeMap<_, _>>();
        let number = |name: &str| -> Result<f64> {
            fields
                .get(name)
                .and_then(|v| v.parse::<f64>().ok())
                .filter(|v| v.is_finite())
                .ok_or_else(|| io_error(format!("missing/invalid {name}")))
        };
        let list = |name: &str| -> Result<Vec<f64>> {
            fields
                .get(name)
                .ok_or_else(|| io_error(format!("missing {name}")))?
                .split(',')
                .map(|v| {
                    v.parse::<f64>()
                        .ok()
                        .filter(|v| v.is_finite())
                        .ok_or_else(|| io_error(format!("invalid {name}")))
                })
                .collect()
        };
        let run = DeviceRun {
            device: fields
                .get("device")
                .ok_or_else(|| io_error("missing device"))?
                .to_string(),
            gpu_start_seconds: number("start")?,
            gpu_end_seconds: number("end")?,
            device_seconds: number("seconds")?,
            driver_path: binary,
        };
        let samples = list("samples")?;
        if run.gpu_end_seconds < run.gpu_start_seconds
            || samples.len() != runs
            || samples.iter().any(|v| *v <= 0.0)
        {
            return Err(io_error("invalid device timestamps"));
        }
        let mut updates = Vec::new();
        for (name, (path, element, len)) in files {
            let bytes = fs::read(path).map_err(io_error)?;
            if bytes.len() != len {
                return Err(io_error("wrong output length"));
            }
            updates.push((name, buffer_from_bytes(element, &bytes)?));
        }
        let result = DeviceBenchmark {
            last: run,
            samples_seconds: samples,
            warmup_runs: fields
                .get("warmup")
                .and_then(|v| v.parse().ok())
                .ok_or_else(|| io_error("invalid warmup"))?,
            load_before: list("load_before")?,
            load_after: list("load_after")?,
        };
        buffers.extend(updates);
        Ok(result)
    }
}
