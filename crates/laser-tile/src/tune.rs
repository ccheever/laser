//! Exhaustive checked on-device schedules, retained evidence, and exact replay.
//! @ref LLP 0010#574-if-the-tile-compiler-is-built — search the declared space;
//! the checker sees every final mapping, and timing never grants correctness.
use crate::gemv::GemvSchedule;
use crate::lowered::MatmulLowering;
use crate::tune_io::{self as io, Journal, hash, object};
use crate::*;
use laser_core::Json;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

pub type Values = BTreeMap<String, String>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Schedule {
    pub parameters: Parameters,
    pub options: LoweringOptions,
    pub gemv: Option<GemvSchedule>,
}
impl Schedule {
    pub fn from_values(kernel: &Kernel, values: &Values) -> Result<Self> {
        let number = |name: &str, default: usize| -> Result<usize> {
            values.get(name).map_or(Ok(default), |s| {
                s.parse().map_err(|_| error(format!("invalid {name}={s}")))
            })
        };
        let matmul = match values
            .get("MATMUL")
            .map(String::as_str)
            .unwrap_or("simdgroup")
        {
            "scalar" => MatmulLowering::Scalar,
            "simdgroup" => MatmulLowering::Simdgroup,
            "mpp" => MatmulLowering::Mpp,
            _ => return Err(error("MATMUL must be scalar, simdgroup, or mpp")),
        };
        let mut parameters = Parameters::new();
        for (name, value) in values {
            if kernel.parameters.contains(name) {
                let integer = value
                    .parse::<i64>()
                    .ok()
                    .filter(|v| v.unsigned_abs() < 9_000_000_000_000_000)
                    .ok_or_else(|| {
                        error(format!(
                            "{name}={value} must be an exactly representable schedule JSON integer"
                        ))
                    })?;
                parameters.insert(name.clone(), integer);
            } else if !["THREADS", "MATMUL", "GEMV_ROWS", "GEMV_UNROLL"].contains(&name.as_str()) {
                return Err(error(format!("unknown schedule dimension {name}")));
            }
        }
        Ok(Self {
            parameters,
            options: LoweringOptions {
                threads_per_threadgroup: number("THREADS", 32)?,
                matmul,
            },
            gemv: if values.contains_key("GEMV_ROWS") || values.contains_key("GEMV_UNROLL") {
                Some(GemvSchedule {
                    rows_per_simdgroup: number("GEMV_ROWS", 1)?,
                    unroll: number("GEMV_UNROLL", 1)?,
                })
            } else {
                None
            },
        })
    }
}

#[derive(Clone, Debug, Default)]
pub struct SearchSpace {
    pub fixed: Values,
    pub axes: Vec<(String, Vec<String>)>,
}
impl SearchSpace {
    /// Cartesian product in declared axis order. No pruning, deduplication,
    /// guessed tile sizes, or dependence on earlier measurements.
    pub fn enumerate(&self) -> Result<Vec<Values>> {
        let mut names: BTreeSet<_> = self.fixed.keys().cloned().collect();
        let mut candidates = vec![self.fixed.clone()];
        for (name, values) in &self.axes {
            if !names.insert(name.clone())
                || values.is_empty()
                || values.iter().any(String::is_empty)
            {
                return Err(error("duplicate or empty search dimension"));
            }
            let count = candidates
                .len()
                .checked_mul(values.len())
                .ok_or_else(|| error("search size overflow"))?;
            if count > 4096 {
                return Err(error(
                    "declare at most 4096 candidates (none were searched)",
                ));
            }
            let mut next = Vec::with_capacity(count);
            for candidate in &candidates {
                for value in values {
                    let mut c = candidate.clone();
                    c.insert(name.clone(), value.clone());
                    next.push(c);
                }
            }
            candidates = next;
        }
        Ok(candidates)
    }
}

#[derive(Clone, Debug)]
pub struct SearchOptions {
    pub epochs: usize,
    pub runs: usize,
    /// Reject when (largest epoch median / smallest epoch median) - 1 exceeds this.
    pub instability: f64,
}
impl Default for SearchOptions {
    fn default() -> Self {
        Self {
            epochs: 3,
            runs: 25,
            instability: 0.15,
        }
    }
}
impl SearchOptions {
    fn validate(&self) -> Result<()> {
        if !(3..=100).contains(&self.epochs)
            || !(20..=10000).contains(&self.runs)
            || !self.instability.is_finite()
            || self.instability < 0.0
        {
            return Err(error(
                "use 3..=100 epochs, 20..=10000 runs, and a finite nonnegative instability threshold",
            ));
        }
        Ok(())
    }
}

pub(crate) fn error(message: impl Into<String>) -> Diagnostic {
    Diagnostic::new("E_SCHEDULE", message)
}

#[derive(Clone, Debug)]
pub enum Program {
    Single(Box<ThreadgroupProgram>),
    Attention(Box<attention::AttentionPlan>),
}
impl Program {
    pub fn check(&self) -> Result<()> {
        match self {
            Self::Single(p) => {
                check(p)?;
            }
            Self::Attention(p) => {
                attention::check_plan(p)?;
            }
        }
        Ok(())
    }
    pub fn sources(&self) -> Result<Vec<String>> {
        match self {
            Self::Single(p) => Ok(vec![emit(p)?]),
            Self::Attention(p) => Ok(attention::emit_plan(p)?.into()),
        }
    }
    pub(crate) fn stages(&self) -> Vec<&ThreadgroupProgram> {
        match self {
            Self::Single(p) => vec![p],
            Self::Attention(p) => vec![&p.split, &p.combine],
        }
    }
}

pub fn lower_schedule(instance: &Instance, schedule: &Schedule) -> Result<Program> {
    if attention::operation(instance).is_ok() {
        if schedule.gemv.is_some() {
            return Err(error("GEMV choices do not apply to attention"));
        }
        Ok(Program::Attention(Box::new(attention::lower(
            instance,
            schedule.options,
        )?)))
    } else {
        let program = match schedule.gemv {
            Some(s) => gemv::lower_with_schedule(instance, schedule.options, s)?,
            None => lower(instance, schedule.options)?,
        };
        Ok(Program::Single(Box::new(program)))
    }
}

pub(crate) enum Bound {
    Outputs(BTreeMap<String, Envelope>),
    Attention(Box<attention::AttentionEnvelope>),
}
impl Bound {
    fn compare(
        &self,
        instance: &Instance,
        expected: &Buffers,
        actual: &Buffers,
    ) -> Result<Comparison> {
        match self {
            Self::Outputs(e) => compare_outputs(instance, expected, actual, e),
            Self::Attention(e) => attention::compare(instance, expected, actual, e),
        }
    }
    pub(crate) fn json(&self) -> Json {
        match self {
            Self::Outputs(e) => object(e.iter().map(|(n, e)| {
                (
                    n.clone(),
                    match e {
                        Envelope::BitExact => object([("kind", "bit-exact".into())]),
                        Envelope::Tolerance { absolute, relative } => object([
                            ("kind", "tolerance".into()),
                            ("absolute", (*absolute).into()),
                            ("relative", (*relative).into()),
                        ]),
                    },
                )
            })),
            Self::Attention(e) => object([
                ("kind", "attention-per-head".into()),
                ("absolute", io::numbers(&e.absolute)),
                ("logit_error", io::numbers(&e.logit_error)),
                ("tokens_per_carry", e.tokens_per_carry.into()),
            ]),
        }
    }
}

pub(crate) struct Prepared {
    instance: Instance,
    program: Program,
    inputs: Arc<Buffers>,
    expected: Arc<Buffers>,
    bound: Bound,
    evidence: Json,
}
type References = BTreeMap<String, (Arc<Buffers>, Arc<Buffers>)>;

fn prepare(kernel: &Kernel, schedule: &Schedule, references: &mut References) -> Result<Prepared> {
    let instance = instantiate(kernel, &schedule.parameters)?;
    let program = lower_schedule(&instance, schedule)?;
    admit(instance, program, references)
}

// Kept as a distinct boundary so regression tests can feed corrupted final IR
// through exactly the admission path that precedes every device call.
pub(crate) fn admit(
    instance: Instance,
    program: Program,
    references: &mut References,
) -> Result<Prepared> {
    let sources = program.sources()?; // TC3 before reference work or device access.
    let key = crate::tune_reference::key(&instance);
    if !references.contains_key(&key) {
        let inputs = Arc::new(synthetic_buffers(&instance));
        let expected = Arc::new(crate::tune_reference::reference(&instance, &inputs)?);
        references.insert(key.clone(), (inputs, expected));
    }
    let (inputs, expected) = references[&key].clone();
    let bound = match &program {
        Program::Single(p) => Bound::Outputs(comparison_envelopes(&instance, p, &inputs)?),
        Program::Attention(p) => Bound::Attention(Box::new(attention::envelope(
            &instance,
            p.split.options,
            &inputs,
        )?)),
    };
    let evidence = object([
        (
            "msl_sha256",
            sources
                .iter()
                .map(|s| Json::from(hash(s.as_bytes())))
                .collect::<Vec<_>>()
                .into(),
        ),
        (
            "input_sha256",
            buffer_hashes(&inputs, &instance, Access::Read),
        ),
        (
            "reference_sha256",
            buffer_hashes(&expected, &instance, Access::Write),
        ),
        ("envelopes", bound.json()),
        (
            "stages",
            program
                .stages()
                .iter()
                .map(|p| {
                    object([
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
                        ("threadgroup_bytes", p.threadgroup_bytes().into()),
                        ("matrix_operations", p.matrix_operations().into()),
                    ])
                })
                .collect::<Vec<_>>()
                .into(),
        ),
    ]);
    Ok(Prepared {
        instance,
        program,
        inputs,
        expected,
        bound,
        evidence,
    })
}

fn buffer_hashes(buffers: &Buffers, instance: &Instance, access: Access) -> Json {
    object(
        instance
            .kernel()
            .buffers
            .iter()
            .filter(|b| b.access == access)
            .map(|b| {
                (
                    b.name.clone(),
                    Json::from(hash(&buffer_bytes(&buffers[&b.name]))),
                )
            }),
    )
}

/// Device boundary for the shared engine. Tests supply deterministic devices;
/// the engine still performs real lowering, TC3, and numerical comparison.
pub(crate) trait Device {
    fn execute(
        &mut self,
        program: &Program,
        buffers: &mut Buffers,
        runs: usize,
        timeout: Duration,
    ) -> Result<DeviceBenchmark>;
}

pub(crate) fn dispatch(
    prepared: &Prepared,
    device: &mut impl Device,
    runs: usize,
    timeout: Duration,
) -> Result<(DeviceBenchmark, Result<Comparison>)> {
    prepared.program.check()?;
    let mut buffers = (*prepared.inputs).clone();
    for b in prepared
        .instance
        .kernel()
        .buffers
        .iter()
        .filter(|b| b.access == Access::Write)
    {
        if let Some(Buffer::F32(v)) = buffers.get_mut(&b.name) {
            v.fill(f32::NAN);
        }
    }
    let measured = device.execute(&prepared.program, &mut buffers, runs, timeout)?;
    let comparison = prepared
        .bound
        .compare(&prepared.instance, &prepared.expected, &buffers);
    Ok((measured, comparison))
}

#[derive(Clone, Debug)]
pub struct CandidateResult {
    pub id: usize,
    pub values: Values,
    pub schedule: Option<Schedule>,
    pub rejection: Option<Diagnostic>,
    pub samples: Vec<Vec<f64>>,
    pub median_seconds: Option<f64>,
    pub epoch_spread: Option<f64>,
    pub unstable: bool,
}
impl CandidateResult {
    fn rank(&mut self, options: &SearchOptions) {
        if self.rejection.is_some() || self.samples.len() != options.epochs {
            return;
        }
        let medians: Vec<_> = self.samples.iter().map(|s| median(s)).collect();
        let lo = medians.iter().copied().fold(f64::INFINITY, f64::min);
        let hi = medians.iter().copied().fold(0.0, f64::max);
        self.epoch_spread = Some(hi / lo - 1.0);
        self.unstable = hi / lo - 1.0 > options.instability;
        self.median_seconds = Some(median(
            &self.samples.iter().flatten().copied().collect::<Vec<_>>(),
        ));
    }
}

pub fn median(samples: &[f64]) -> f64 {
    let mut values = samples.to_vec();
    values.sort_by(f64::total_cmp);
    (values[(values.len() - 1) / 2] + values[values.len() / 2]) * 0.5
}

pub(crate) fn winner(results: &[CandidateResult]) -> Option<usize> {
    results
        .iter()
        .filter(|r| r.rejection.is_none() && !r.unstable && r.median_seconds.is_some())
        .min_by(|a, b| {
            a.median_seconds
                .unwrap()
                .total_cmp(&b.median_seconds.unwrap())
                .then(a.id.cmp(&b.id))
        })
        .map(|r| r.id)
}

/// Deterministic rotation plus alternating direction; every epoch retains its
/// actual order. Consecutive orders differ whenever two candidates survive.
pub(crate) fn epoch_order(ids: &[usize], epoch: usize) -> Vec<usize> {
    let mut order = ids.to_vec();
    if !order.is_empty() {
        let n = order.len();
        if n > 2 {
            order.rotate_left(epoch % n);
        }
        if epoch % 2 == 1 {
            order.reverse();
        }
    }
    order
}

pub struct SearchResult {
    pub candidates: Vec<CandidateResult>,
    pub winner: Option<usize>,
    pub schedule: Option<Json>,
    pub journal: PathBuf,
}

/// Run a checked exhaustive search. The JSONL file is created exclusively and
/// flushed after every record, including rejection. No winner is written until
/// all epochs finish; a failed search cannot leave a plausible partial winner.
pub fn search(
    source: &Path,
    space: &SearchSpace,
    options: &SearchOptions,
    output: &Path,
) -> Result<SearchResult> {
    let text = std::fs::read_to_string(source).map_err(io::io_error)?;
    let path = std::fs::canonicalize(source).map_err(io::io_error)?;
    search_with(
        &text,
        &path,
        space,
        options,
        output,
        &mut crate::tune_device::MetalDevice,
        true,
    )
}

pub(crate) fn search_with(
    source: &str,
    source_path: &Path,
    space: &SearchSpace,
    options: &SearchOptions,
    output: &Path,
    device: &mut impl Device,
    locked: bool,
) -> Result<SearchResult> {
    options.validate()?;
    let values = space.enumerate()?;
    let kernel = parse(source)?;
    let mut journal = Journal::create(output)?;
    let provenance = io::provenance(source, source_path)?;
    journal.record(object([
        ("event", "search".into()),
        ("provenance", provenance.clone()),
        ("epochs", options.epochs.into()),
        ("runs_per_epoch", options.runs.into()),
        ("instability", options.instability.into()),
        (
            "spread_definition",
            "max(epoch_median)/min(epoch_median)-1".into(),
        ),
        ("ranking", "pooled median; ties by declaration order".into()),
        ("candidates", values.len().into()),
        ("warmup_min_seconds", 0.25.into()),
        ("warmup_min_runs", 5usize.into()),
        (
            "clock",
            "MTLCommandBuffer GPUStartTime/GPUEndTime; full plan per sample".into(),
        ),
        (
            "conditioning",
            "candidate-only warmup, fresh process per candidate/epoch".into(),
        ),
        ("fixed", io::values_json(&space.fixed)),
        (
            "axes",
            space
                .axes
                .iter()
                .map(|(n, v)| {
                    object([
                        ("name", n.clone().into()),
                        (
                            "values",
                            v.iter().cloned().map(Json::from).collect::<Vec<_>>().into(),
                        ),
                    ])
                })
                .collect::<Vec<_>>()
                .into(),
        ),
    ]))?;
    let mut references = References::new();
    let mut prepared = BTreeMap::new();
    let mut results = Vec::new();
    for (id, values) in values.into_iter().enumerate() {
        eprintln!("tile tune: candidate {id} lower/check/validate");
        journal.record(object([
            ("event", "candidate".into()),
            ("id", id.into()),
            ("values", io::values_json(&values)),
        ]))?;
        let mut result = CandidateResult {
            id,
            values,
            schedule: None,
            rejection: None,
            samples: vec![],
            median_seconds: None,
            epoch_spread: None,
            unstable: false,
        };
        let admitted = (|| {
            let schedule = Schedule::from_values(&kernel, &result.values)?;
            result.schedule = Some(schedule.clone());
            let p = prepare(&kernel, &schedule, &mut references)?;
            journal.record(object([
                ("event", "checked".into()),
                ("id", id.into()),
                ("schedule", io::schedule_json(&schedule)),
                ("evidence", p.evidence.clone()),
            ]))?;
            // One unreported correctness launch before ANY timed epoch.
            let (_, comparison) = dispatch(&p, device, 1, Duration::from_secs(120))?;
            let comparison = comparison?;
            journal.record(object([
                ("event", "validated".into()),
                ("id", id.into()),
                ("comparison", io::comparison_json(&comparison)),
            ]))?;
            Ok(p)
        })();
        match admitted {
            Ok(p) => {
                prepared.insert(id, p);
            }
            Err(e) => {
                journal.rejection(id, "admission", &e)?;
                result.rejection = Some(e);
            }
        }
        results.push(result);
    }
    for epoch in 0..options.epochs {
        let ids = prepared
            .keys()
            .copied()
            .filter(|id| results[*id].rejection.is_none())
            .collect::<Vec<_>>();
        if ids.is_empty() {
            break;
        }
        let order = epoch_order(&ids, epoch);
        let guard = if locked {
            Some(io::TimingLock::acquire()?)
        } else {
            None
        };
        eprintln!(
            "tile tune: epoch {}/{} ({} candidates)",
            epoch + 1,
            options.epochs,
            order.len()
        );
        journal.record(object([
            ("event", "epoch_start".into()),
            ("epoch", epoch.into()),
            (
                "order",
                order
                    .iter()
                    .map(|v| Json::from(*v))
                    .collect::<Vec<_>>()
                    .into(),
            ),
            ("snapshot", io::snapshot()),
            (
                "lock",
                guard
                    .as_ref()
                    .map(|g| g.path.to_string_lossy().to_string())
                    .into(),
            ),
        ]))?;
        for (position, id) in order.into_iter().enumerate() {
            let before = io::snapshot();
            let timeout = guard
                .as_ref()
                .map_or(Ok(Duration::from_secs(120)), |g| g.remaining())?;
            let attempt = dispatch(
                &prepared[&id],
                device,
                options.runs,
                timeout.min(Duration::from_secs(120)),
            );
            let after = io::snapshot();
            match attempt {
                Ok((measured, comparison)) => {
                    if measured.samples_seconds.len() != options.runs
                        || measured
                            .samples_seconds
                            .iter()
                            .any(|x| !x.is_finite() || *x <= 0.0)
                    {
                        let e = error("device returned invalid sample count or interval");
                        journal.rejection(id, "timing", &e)?;
                        results[id].rejection = Some(e);
                        continue;
                    }
                    journal.record(io::measurement_json(
                        id,
                        epoch,
                        position,
                        &measured,
                        &comparison,
                        before,
                        after,
                    ))?;
                    results[id].samples.push(measured.samples_seconds);
                    if let Err(e) = comparison {
                        journal.rejection(id, "post-validation", &e)?;
                        results[id].rejection = Some(e);
                    }
                }
                Err(e) => {
                    journal.record(object([
                        ("event", "failed_attempt".into()),
                        ("id", id.into()),
                        ("epoch", epoch.into()),
                        ("before", before),
                        ("after", after),
                    ]))?;
                    journal.rejection(id, "timing-or-post-validation", &e)?;
                    results[id].rejection = Some(e);
                }
            }
        }
        journal.record(object([
            ("event", "epoch_end".into()),
            ("epoch", epoch.into()),
            ("snapshot", io::snapshot()),
            ("lock_seconds", guard.as_ref().map(|g| g.elapsed()).into()),
        ]))?;
        drop(guard); // Release between epochs, including during ranking/output.
    }
    for r in &mut results {
        r.rank(options);
        journal.record(io::result_json(r))?;
    }
    let selected = winner(&results);
    let schedule = selected.map(|id| {
        object([
            ("format", "laser-tile-schedule-v1".into()),
            ("winner", id.into()),
            (
                "schedule",
                io::schedule_json(results[id].schedule.as_ref().unwrap()),
            ),
            ("provenance", provenance.clone()),
            ("evidence", prepared[&id].evidence.clone()),
            ("median_seconds", results[id].median_seconds.into()),
            ("epoch_spread", results[id].epoch_spread.into()),
            ("instability", options.instability.into()),
            ("epochs", options.epochs.into()),
            ("runs_per_epoch", options.runs.into()),
            ("journal", journal.path.to_string_lossy().to_string().into()),
        ])
    });
    journal.record(object([
        ("event", "selection".into()),
        ("winner", selected.into()),
    ]))?;
    if let Some(value) = &schedule {
        journal.publish(output, value)?;
    }
    Ok(SearchResult {
        candidates: results,
        winner: selected,
        schedule,
        journal: journal.path.clone(),
    })
}

/// Uses the embedded source and fully specified choices, not current defaults.
/// Re-lowers, rechecks, and compares emitted source, input, reference, envelope,
/// dispatch and driver hashes before a new correctness launch.
pub fn replay(path: &Path) -> Result<Json> {
    let text = std::fs::read_to_string(path).map_err(io::io_error)?;
    let document = Json::parse(&text).map_err(io::io_error)?;
    replay_with(&document, &mut crate::tune_device::MetalDevice)
}

/// Load the exact recorded plan for another host/graph consumer. This performs
/// replay's source, TC3, input/reference, envelope, dispatch and driver checks;
/// callers must preserve the checked plan's bindings and dependency barriers.
pub fn load_checked(path: &Path) -> Result<(Schedule, Program)> {
    let text = std::fs::read_to_string(path).map_err(io::io_error)?;
    let document = Json::parse(&text).map_err(io::io_error)?;
    let (schedule, prepared) = prepare_replay(&document)?;
    Ok((schedule, prepared.program))
}

fn prepare_replay(document: &Json) -> Result<(Schedule, Prepared)> {
    if io::string(document, "format")? != "laser-tile-schedule-v1" {
        return Err(error("unsupported schedule format"));
    }
    let provenance = io::field(document, "provenance")?;
    let source = io::string(provenance, "source")?;
    if hash(source.as_bytes()) != io::string(provenance, "source_sha256")? {
        return Err(error("schedule source hash differs"));
    }
    if io::driver_hash() != io::string(provenance, "driver_source_sha256")? {
        return Err(error("driver source changed; retune before replay"));
    }
    let schedule = io::read_schedule(io::field(document, "schedule")?)?;
    let p = prepare(&parse(source)?, &schedule, &mut References::new())?;
    if p.evidence.to_string_compact() != io::field(document, "evidence")?.to_string_compact() {
        return Err(error(
            "replay differs in emitted code, dispatch, inputs, reference, or envelope",
        ));
    }
    Ok((schedule, p))
}

pub(crate) fn replay_with(document: &Json, device: &mut impl Device) -> Result<Json> {
    let (schedule, p) = prepare_replay(document)?;
    let (_, comparison) = dispatch(&p, device, 1, Duration::from_secs(120))?;
    let comparison = comparison?;
    Ok(object([
        ("status", "agreement".into()),
        ("schedule", io::schedule_json(&schedule)),
        ("evidence", p.evidence),
        ("comparison", io::comparison_json(&comparison)),
        ("timing", "correctness launch only; not a benchmark".into()),
    ]))
}
