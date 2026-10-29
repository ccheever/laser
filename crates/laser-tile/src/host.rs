use crate::*;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Clone, Debug)]
pub struct DeviceRun {
    pub device: String,
    pub gpu_start_seconds: f64,
    pub gpu_end_seconds: f64,
    pub device_seconds: f64,
    pub driver_path: PathBuf,
}

#[derive(Clone, Debug)]
pub struct DeviceBenchmark {
    /// The last dispatch; its timestamps are not the median timestamps.
    pub last: DeviceRun,
    pub samples_seconds: Vec<f64>,
    pub warmup_runs: usize,
    pub load_before: Vec<f64>,
    pub load_after: Vec<f64>,
}

impl DeviceBenchmark {
    pub fn median_seconds(&self) -> f64 {
        let mut samples = self.samples_seconds.clone();
        samples.sort_by(f64::total_cmp);
        let n = samples.len();
        (samples[(n - 1) / 2] + samples[n / 2]) * 0.5
    }
}

pub(crate) fn io_error(error: impl std::fmt::Display) -> Diagnostic {
    Diagnostic::new("E_DEVICE_IO", error.to_string())
}

pub(crate) fn cache_dir() -> PathBuf {
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target"));
    target.join("laser-tile")
}

pub(crate) struct Scratch(pub(crate) PathBuf);
impl Scratch {
    pub(crate) fn new(parent: &Path) -> Result<Self> {
        fs::create_dir_all(parent).map_err(io_error)?;
        for attempt in 0..100 {
            let stamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_err(io_error)?
                .as_nanos();
            let path = parent.join(format!("run-{}-{stamp}-{attempt}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => return Ok(Self(path)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(io_error(e)),
            }
        }
        Err(io_error("cannot create unique driver scratch directory"))
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Build once per driver-source version. Concurrent builders publish complete
/// binaries with atomic rename. No GPU access is needed to build the driver.
pub fn build_driver() -> Result<PathBuf> {
    if !cfg!(target_os = "macos") {
        return Err(Diagnostic::new(
            "E_DEVICE_UNAVAILABLE",
            "Metal host execution requires macOS",
        ));
    }
    let source = include_str!("driver.m").replace(
        "#include \"attention_driver.m\"",
        include_str!("attention_driver.m"),
    );
    let hash = source.bytes().fold(0xcbf29ce484222325u64, |a, b| {
        (a ^ u64::from(b)).wrapping_mul(0x100000001b3)
    });
    let cache = cache_dir();
    let binary = cache.join(format!("driver-{hash:016x}"));
    if binary.is_file() {
        return Ok(binary);
    }
    let scratch = Scratch::new(&cache)?;
    let input = scratch.0.join("driver.m");
    let output = scratch.0.join("driver");
    fs::write(&input, &source).map_err(io_error)?;
    let built = Command::new("clang")
        .args([
            "-fobjc-arc",
            "-O2",
            "-framework",
            "Metal",
            "-framework",
            "Foundation",
        ])
        .arg(&input)
        .arg("-o")
        .arg(&output)
        .output()
        .map_err(io_error)?;
    if !built.status.success() {
        return Err(Diagnostic::new(
            "E_DRIVER_BUILD",
            String::from_utf8_lossy(&built.stderr),
        ));
    }
    fs::rename(input, cache.join(format!("driver-{hash:016x}.m"))).map_err(io_error)?;
    fs::rename(output, &binary).map_err(io_error)?;
    Ok(binary)
}

pub fn validate_device_bindings(program: &ThreadgroupProgram, buffers: &Buffers) -> Result<()> {
    if buffers.len() != program.device_buffers.len() {
        return Err(Diagnostic::new(
            "E_BINDING",
            "host binding count differs from kernel buffer count",
        ));
    }
    for b in &program.device_buffers {
        let actual = buffers.get(&b.binding).ok_or_else(|| {
            Diagnostic::new("E_BINDING", format!("missing buffer '{}'", b.binding))
        })?;
        if actual.element() != b.element || actual.len() != b.shape[0] * b.shape[1] {
            return Err(Diagnostic::new(
                "E_BINDING",
                format!(
                    "buffer '{}': expected {} {:?}, got {} elements of {}",
                    b.binding,
                    b.element,
                    b.shape,
                    actual.len(),
                    actual.element()
                ),
            ));
        }
    }
    Ok(())
}

/// Run exactly one dispatch. Callers choose when to access a GPU; only the test
/// suite uses LASER_TILE_DEVICE as its opt-in gate. Outputs change after success.
pub fn run_device(program: &ThreadgroupProgram, buffers: &mut Buffers) -> Result<DeviceRun> {
    Ok(execute_device(program, buffers, 1)?.last)
}

/// Resident buffers and one compiled pipeline, at least five warmups and
/// 250 ms, then independent single-dispatch command buffers. Compilation, I/O,
/// buffer allocation, and validation are outside GPU timestamps.
pub fn benchmark_device(
    program: &ThreadgroupProgram,
    buffers: &mut Buffers,
    runs: usize,
) -> Result<DeviceBenchmark> {
    if !(20..=10000).contains(&runs) {
        return Err(Diagnostic::new(
            "E_SCHEDULE",
            "benchmark needs 20..=10000 samples",
        ));
    }
    execute_device(program, buffers, runs)
}

fn execute_device(
    program: &ThreadgroupProgram,
    buffers: &mut Buffers,
    runs: usize,
) -> Result<DeviceBenchmark> {
    let source = emit(program)?;
    run_source(program, buffers, source, runs)
}

/// DEBUG ONLY: runs unvalidated code, with no race or barrier guarantees.
pub fn run_device_debug_unchecked(
    program: &ThreadgroupProgram,
    buffers: &mut Buffers,
) -> Result<DeviceRun> {
    Ok(run_source(program, buffers, print_msl_debug_unchecked(program), 1)?.last)
}

fn run_source(
    program: &ThreadgroupProgram,
    buffers: &mut Buffers,
    source: String,
    runs: usize,
) -> Result<DeviceBenchmark> {
    validate_device_bindings(program, buffers)?;
    if program.device_buffers.len() > 31 || program.grid.iter().any(|&x| x > u32::MAX as usize) {
        return Err(Diagnostic::new(
            "E_RESOURCE",
            "Metal supports at most 31 buffers and u32 grid coordinates",
        ));
    }
    let driver_path = build_driver()?;
    let scratch = Scratch::new(&cache_dir())?;
    let msl = scratch.0.join("kernel.metal");
    fs::write(&msl, source).map_err(io_error)?;
    let mut command = Command::new(&driver_path);
    command.env("LASER_TILE_BENCH_RUNS", runs.to_string());
    command
        .arg(&msl)
        .arg(&program.entry)
        .arg(program.grid[0].to_string())
        .arg(program.grid[1].to_string())
        .arg(program.options.threads_per_threadgroup.to_string())
        .arg(if program.matrix_operations() > 0 {
            "1"
        } else {
            "0"
        })
        .arg(program.device_buffers.len().to_string());
    let mut files = Vec::new();
    for (i, b) in program.device_buffers.iter().enumerate() {
        let path = scratch.0.join(format!("buffer-{i}.bin"));
        let bytes = buffer_bytes(&buffers[&b.binding]);
        fs::write(&path, &bytes).map_err(io_error)?;
        command
            .arg(&path)
            .arg(bytes.len().to_string())
            .arg(if b.access == Access::Write { "w" } else { "r" });
        files.push(path);
    }
    let result = command.output().map_err(io_error)?;
    if !result.status.success() {
        return Err(Diagnostic::new(
            "E_METAL",
            format!(
                "driver {}: {}",
                result.status,
                String::from_utf8_lossy(&result.stderr)
            ),
        ));
    }
    let stdout = String::from_utf8(result.stdout).map_err(io_error)?;
    let fields = stdout
        .lines()
        .filter_map(|line| line.split_once('='))
        .collect::<std::collections::BTreeMap<_, _>>();
    let field = |name: &str| -> Result<f64> {
        fields
            .get(name)
            .and_then(|s| s.parse::<f64>().ok())
            .filter(|n| n.is_finite())
            .ok_or_else(|| io_error(format!("missing/invalid GPU timestamp '{name}'")))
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
        return Err(io_error("GPU timestamps are not monotonic"));
    }
    let mut updates = Vec::new();
    for (b, path) in program.device_buffers.iter().zip(files) {
        if b.access != Access::Write {
            continue;
        }
        let bytes = fs::read(path).map_err(io_error)?;
        let output = buffer_from_bytes(b.element, &bytes)?;
        if output.len() != b.shape[0] * b.shape[1] {
            return Err(io_error("driver output has wrong length"));
        }
        updates.push((b.binding.clone(), output));
    }
    let list = |name: &str| -> Result<Vec<f64>> {
        fields
            .get(name)
            .ok_or_else(|| io_error(format!("missing '{name}'")))?
            .split(',')
            .map(|s| {
                s.parse::<f64>()
                    .ok()
                    .filter(|v| v.is_finite())
                    .ok_or_else(|| io_error(format!("invalid '{name}'")))
            })
            .collect()
    };
    let samples_seconds = list("samples")?;
    if samples_seconds.len() != runs || samples_seconds.iter().any(|v| *v <= 0.0) {
        return Err(io_error("invalid device timing samples"));
    }
    let measured = DeviceBenchmark {
        last: run,
        samples_seconds,
        warmup_runs: fields
            .get("warmup")
            .and_then(|s| s.parse().ok())
            .ok_or_else(|| io_error("invalid warmup count"))?,
        load_before: list("load_before")?,
        load_after: list("load_after")?,
    };
    buffers.extend(updates);
    Ok(measured)
}
