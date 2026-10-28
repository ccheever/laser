//! Versioned schedule/journal wire format and per-epoch shared-machine lock.
use crate::tune::*;
use crate::{Comparison, DeviceBenchmark, Diagnostic, LoweringOptions, Result};
use crate::{gemv::GemvSchedule, lowered::MatmulLowering};
use laser_core::Json;
use std::{
    fs::{self, File, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

pub(crate) fn io_error(e: impl std::fmt::Display) -> Diagnostic {
    Diagnostic::new("E_TUNE_IO", e.to_string())
}
pub(crate) fn hash(bytes: &[u8]) -> String {
    laser_core::sha256::sha256_hex(bytes)
}
pub(crate) fn object<K: Into<String>>(pairs: impl IntoIterator<Item = (K, Json)>) -> Json {
    let mut out = Json::object();
    for (k, v) in pairs {
        out.set(k, v);
    }
    out
}
pub(crate) fn numbers(values: &[f64]) -> Json {
    values
        .iter()
        .copied()
        .map(Json::from)
        .collect::<Vec<_>>()
        .into()
}
pub(crate) fn values_json(values: &Values) -> Json {
    object(
        values
            .iter()
            .map(|(k, v)| (k.clone(), Json::from(v.clone()))),
    )
}
pub(crate) fn comparison_json(c: &Comparison) -> Json {
    object([
        ("elements", c.elements.into()),
        ("maximum_absolute_error", c.maximum_absolute_error.into()),
    ])
}
pub(crate) fn schedule_json(s: &Schedule) -> Json {
    object([
        (
            "parameters",
            object(
                s.parameters
                    .iter()
                    .map(|(k, v)| (k.clone(), Json::from(*v))),
            ),
        ),
        ("threads", s.options.threads_per_threadgroup.into()),
        (
            "matmul",
            match s.options.matmul {
                MatmulLowering::Scalar => "scalar",
                MatmulLowering::Simdgroup => "simdgroup",
                MatmulLowering::Mpp => "mpp",
            }
            .into(),
        ),
        (
            "gemv",
            s.gemv
                .map(|g| {
                    object([
                        ("rows_per_simdgroup", g.rows_per_simdgroup.into()),
                        ("unroll", g.unroll.into()),
                    ])
                })
                .into(),
        ),
    ])
}
pub(crate) fn field<'a>(v: &'a Json, name: &str) -> Result<&'a Json> {
    v.get(name)
        .ok_or_else(|| error(format!("missing schedule field {name}")))
}
pub(crate) fn string<'a>(v: &'a Json, name: &str) -> Result<&'a str> {
    field(v, name)?
        .as_str()
        .ok_or_else(|| error(format!("invalid string field {name}")))
}
fn integer(v: &Json, name: &str) -> Result<usize> {
    field(v, name)?
        .as_i64()
        .and_then(|v| usize::try_from(v).ok())
        .ok_or_else(|| error(format!("invalid integer field {name}")))
}
pub(crate) fn read_schedule(v: &Json) -> Result<Schedule> {
    let mut parameters = crate::Parameters::new();
    for (n, v) in field(v, "parameters")?
        .as_object()
        .ok_or_else(|| error("invalid parameters"))?
    {
        let x = v.as_i64().ok_or_else(|| error("invalid parameter value"))?;
        if parameters.insert(n.clone(), x).is_some() {
            return Err(error("duplicate parameter"));
        }
    }
    let matmul = match string(v, "matmul")? {
        "scalar" => MatmulLowering::Scalar,
        "simdgroup" => MatmulLowering::Simdgroup,
        "mpp" => MatmulLowering::Mpp,
        _ => return Err(error("invalid matmul choice")),
    };
    let gemv = match field(v, "gemv")? {
        Json::Null => None,
        g => Some(GemvSchedule {
            rows_per_simdgroup: integer(g, "rows_per_simdgroup")?,
            unroll: integer(g, "unroll")?,
        }),
    };
    Ok(Schedule {
        parameters,
        options: LoweringOptions {
            threads_per_threadgroup: integer(v, "threads")?,
            matmul,
        },
        gemv,
    })
}

pub(crate) fn driver_hash() -> String {
    hash(include_bytes!("tune_driver.m"))
}
pub(crate) fn provenance(source: &str, source_path: &Path) -> Result<Json> {
    let executable = std::env::current_exe().map_err(io_error)?;
    Ok(object([
        (
            "source_path",
            source_path.to_string_lossy().to_string().into(),
        ),
        ("source", source.into()),
        ("source_sha256", hash(source.as_bytes()).into()),
        ("driver_source_sha256", driver_hash().into()),
        (
            "executable",
            executable.to_string_lossy().to_string().into(),
        ),
        (
            "executable_sha256",
            hash(&fs::read(executable).map_err(io_error)?).into(),
        ),
        ("environment", command_output("sw_vers", &[]).into()),
        (
            "hardware",
            command_output("sysctl", &["-n", "hw.model", "machdep.cpu.brand_string"]).into(),
        ),
        (
            "metal_toolchain",
            command_output("xcrun", &["metal", "--version"]).into(),
        ),
        (
            "fixture",
            "synthetic_buffers v1; exact input hashes per candidate".into(),
        ),
    ]))
}
fn command_output(program: &str, args: &[&str]) -> String {
    match Command::new(program).args(args).output() {
        Ok(o) => format!(
            "{}{}",
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        )
        .trim()
        .to_string(),
        Err(e) => format!("unavailable: {e}"),
    }
}
pub(crate) fn snapshot() -> Json {
    let processes = command_output("ps", &["-axo", "pid,ppid,comm"]);
    let gpu = processes
        .lines()
        .filter(|s| {
            let s = s.to_lowercase();
            [
                "metal",
                "laser",
                "gemv",
                "gemm",
                "decode",
                "llama",
                "mlx",
                "python",
                "cargo",
                "windowserver",
                "test-backend",
            ]
            .iter()
            .any(|n| s.contains(n))
        })
        .map(|s| Json::from(s.trim()))
        .collect::<Vec<_>>();
    object([
        ("unix_seconds", unix_seconds().into()),
        (
            "load",
            command_output("sysctl", &["-n", "vm.loadavg"]).into(),
        ),
        ("possible_gpu_processes", gpu.into()),
    ])
}
fn unix_seconds() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64()
}

pub(crate) struct Journal {
    pub path: PathBuf,
    file: File,
}
impl Journal {
    pub fn create(output: &Path) -> Result<Self> {
        if output.exists() {
            return Err(io_error(
                "schedule output already exists; choose a fresh --out",
            ));
        }
        let path = output.with_extension("jsonl");
        if path == output {
            return Err(io_error("--out must differ from its .jsonl journal"));
        }
        if let Some(parent) = output.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::create_dir_all(parent).map_err(io_error)?;
        }
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(io_error)?;
        Ok(Self { path, file })
    }
    pub fn record(&mut self, mut value: Json) -> Result<()> {
        value.set("unofficial", true);
        value.set("machine", "Studio B, shared");
        value.set("unix_seconds", unix_seconds());
        writeln!(self.file, "{}", value.to_string_compact()).map_err(io_error)?;
        self.file.flush().map_err(io_error)
    }
    pub fn rejection(&mut self, id: usize, phase: &str, e: &Diagnostic) -> Result<()> {
        self.record(object([
            ("event", "rejected".into()),
            ("id", id.into()),
            ("phase", phase.into()),
            ("code", e.code.into()),
            ("message", e.message.clone().into()),
        ]))
    }
    pub fn publish(&mut self, output: &Path, value: &Json) -> Result<()> {
        self.file.sync_all().map_err(io_error)?;
        let mut value = value.clone();
        value.set("unofficial", true);
        value.set("machine", "Studio B, shared");
        value.set(
            "journal_sha256",
            hash(&fs::read(&self.path).map_err(io_error)?),
        );
        let parent = output
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let scratch = crate::host::Scratch::new(parent)?;
        let temporary = scratch.0.join("schedule.json");
        let mut file = File::create(&temporary).map_err(io_error)?;
        writeln!(file, "{}", value.to_string_compact()).map_err(io_error)?;
        file.sync_all().map_err(io_error)?;
        // Same-filesystem publication is atomic and refuses to replace an
        // existing winner, including one created since Journal::create.
        fs::hard_link(&temporary, output).map_err(io_error)
    }
}

pub(crate) fn measurement_json(
    id: usize,
    epoch: usize,
    position: usize,
    m: &DeviceBenchmark,
    c: &Result<Comparison>,
    before: Json,
    after: Json,
) -> Json {
    object([
        ("event", "samples".into()),
        ("id", id.into()),
        ("epoch", epoch.into()),
        ("position", position.into()),
        ("device", m.last.device.clone().into()),
        ("last_gpu_start_seconds", m.last.gpu_start_seconds.into()),
        ("last_gpu_end_seconds", m.last.gpu_end_seconds.into()),
        ("samples_seconds", numbers(&m.samples_seconds)),
        ("median_seconds", m.median_seconds().into()),
        ("warmup_runs", m.warmup_runs.into()),
        ("load_before", numbers(&m.load_before)),
        ("load_after", numbers(&m.load_after)),
        ("before", before),
        ("after", after),
        ("comparison", c.as_ref().ok().map(comparison_json).into()),
        (
            "agreement_error",
            c.as_ref()
                .err()
                .map(|e| {
                    object([
                        ("code", e.code.into()),
                        ("message", e.message.clone().into()),
                    ])
                })
                .into(),
        ),
    ])
}
pub(crate) fn result_json(r: &CandidateResult) -> Json {
    object([
        ("event", "rank".into()),
        ("id", r.id.into()),
        ("values", values_json(&r.values)),
        ("median_seconds", r.median_seconds.into()),
        (
            "epoch_medians",
            r.samples
                .iter()
                .map(|s| Json::from(median(s)))
                .collect::<Vec<_>>()
                .into(),
        ),
        ("epoch_spread", r.epoch_spread.into()),
        ("unstable", r.unstable.into()),
        (
            "rejection",
            r.rejection.as_ref().map(|e| Json::from(e.code)).into(),
        ),
    ])
}

pub(crate) struct TimingLock {
    pub path: PathBuf,
    start: Instant,
}
impl TimingLock {
    pub fn acquire() -> Result<Self> {
        let home = std::env::var_os("HOME")
            .ok_or_else(|| io_error("HOME is required for the shared timing lock"))?;
        let path = PathBuf::from(home).join("projects/laser-lanes/.gpu-timing.lock");
        loop {
            match fs::create_dir(&path) {
                Ok(()) => {
                    return Ok(Self {
                        path,
                        start: Instant::now(),
                    });
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                    eprintln!("tile tune: waiting for shared GPU timing lock (retry in 15s)");
                    std::thread::sleep(Duration::from_secs(15));
                }
                Err(e) => return Err(io_error(e)),
            }
        }
    }
    pub fn remaining(&self) -> Result<Duration> {
        Duration::from_secs(540)
            .checked_sub(self.start.elapsed())
            .filter(|d| d.as_secs() > 0)
            .ok_or_else(|| {
                Diagnostic::new(
                    "E_TUNE_TIMEOUT",
                    "epoch exhausted its 540 second lock budget; use a smaller declared space",
                )
            })
    }
    pub fn elapsed(&self) -> f64 {
        self.start.elapsed().as_secs_f64()
    }
}
impl Drop for TimingLock {
    fn drop(&mut self) {
        if let Err(e) = fs::remove_dir(&self.path) {
            eprintln!("tile tune: could not release {}: {e}", self.path.display());
        }
    }
}
