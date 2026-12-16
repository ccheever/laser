use super::*;
use exact_js_api::RuntimeFault;
use std::cell::OnceCell;

pub(super) struct Compiled {
    pub(super) plan: Plan,
    pub(super) bytecode: Vec<u8>,
}
pub(super) struct Execution {
    pub(super) carrier: IbexAppCarrier,
}
pub(super) enum BuildFailure {
    Deadline(Duration),
    Invalid(String),
}
impl BuildFailure {
    pub(super) fn reply(&self, name: &str) -> Reply {
        let why = match self {
            Self::Deadline(d) => message(10, name, "", *d),
            Self::Invalid(detail) => message(20, name, detail, Duration::ZERO),
        };
        fail(CallFailureKind::Unavailable, why)
    }
}

impl Compiled {
    pub(super) fn build(
        app: &Path,
        bytes: &[u8],
        options: &Options,
        deadline: &Deadline,
    ) -> Result<Self, String> {
        let mut plan: Option<Plan> = None;
        let mut names = Vec::new();
        let mut dts = String::new();
        let mut tools = None;
        let bundle: OnceCell<exact_js_ts_build::BuiltBundle> = OnceCell::new();
        let mut input = None;
        let mut bytecode = None;
        let mut failure = None;
        let mut op = jc_build(0, true, false).unwrap();
        loop {
            match op {
                9 => {
                    return Ok(Self {
                        plan: plan.unwrap(),
                        bytecode: bytecode.unwrap(),
                    })
                }
                11 => return Err(failure.unwrap()),
                _ => {}
            }
            let result = (|| -> Result<(), String> {
                match op {
                    1 => plan = Some(Plan::decode(bytes).map_err(|e| e.to_string())?),
                    2 => {
                        let p = plan.as_ref().unwrap();
                        for row in &p.sources {
                            let n = p.str(row.name);
                            if jc_source(
                                n.as_bytes(),
                                p.module_named(n).is_some(),
                                p.fetch_named(n).is_some(),
                            )
                            .unwrap()
                            {
                                names.push(n.to_owned())
                            }
                        }
                    }
                    3 => dts = contract::typescript(plan.as_ref().unwrap())?,
                    4 => tools = Some(Tools::resolve().map_err(|e| e.to_string())?),
                    5 => {
                        let built = build_with_output(
                            tools.as_ref().unwrap(),
                            &BuildRequest {
                                app_dir: app,
                                entry_file: &literal(7),
                                contract_dts: &dts,
                                expected_sources: &names,
                                dep_root: None,
                                grants: Default::default(),
                                mode: options.mode,
                            },
                            &|cmd| deadline.output(cmd),
                        )
                        .map_err(|e| e.to_string())?;
                        assert!(bundle.set(built).is_ok());
                    }
                    6 => {
                        bundle
                            .get()
                            .unwrap()
                            .bundle_mjs
                            .export()
                            .ok_or_else(|| literal(5))?;
                    }
                    7 => {
                        let b = &bundle.get().unwrap().bundle_mjs;
                        let export = b.export().unwrap();
                        input = Some(
                            BundleInput::admit(b, export.range.clone(), &export.bindings)
                                .map_err(|e| e.to_string())?,
                        );
                    }
                    8 => {
                        let range = bundle.get().unwrap().manifest.export_range.clone();
                        bytecode = Some(
                            compile_bundle(&literal(8), input.as_ref().unwrap(), range)
                                .map_err(|e| e.to_string())?
                                .bytes,
                        )
                    }
                    _ => unreachable!(),
                }
                Ok(())
            })();
            failure = result.err();
            op = jc_build(op, failure.is_none(), false).unwrap()
        }
    }
}
type Opened = Result<(Execution, Compiled), String>;
type Publish = fn(&mut Option<Compiled>, Opened, bool, Duration) -> Result<Execution, BuildFailure>;
impl Execution {
    pub(super) fn prepare(
        app: &Path,
        plan: &[u8],
        o: &Options,
        cache: &Mutex<Option<Compiled>>,
    ) -> Result<Self, BuildFailure> {
        Self::prepare_with(app, plan, o, cache, |_| {}, Self::keep)
    }
    pub(super) fn prepare_with(
        app: &Path,
        plan: &[u8],
        o: &Options,
        cache: &Mutex<Option<Compiled>>,
        after: impl FnOnce(&mut Deadline),
        publish: Publish,
    ) -> Result<Self, BuildFailure> {
        let mut held = cache
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if jc_build(0, true, held.is_some()).unwrap() == 9 {
            return Self::open(held.as_ref().unwrap(), o).map_err(BuildFailure::Invalid);
        }
        o.counts.add(2, 1);
        let mut clock = Deadline::new(o.bundle_timeout);
        let built =
            Compiled::build(app, plan, o, &clock).and_then(|c| Self::open(&c, o).map(|e| (e, c)));
        after(&mut clock);
        publish(&mut held, built, clock.expired(), o.bundle_timeout)
    }
    pub(super) fn keep(
        held: &mut Option<Compiled>,
        built: Opened,
        expired: bool,
        limit: Duration,
    ) -> Result<Self, BuildFailure> {
        match jc_keep(expired, built.is_ok()).unwrap() {
            0 => {
                let (exec, c) = built.ok().unwrap();
                *held = Some(c);
                Ok(exec)
            }
            1 => Err(BuildFailure::Deadline(limit)),
            2 => Err(BuildFailure::Invalid(built.err().unwrap())),
            _ => unreachable!(),
        }
    }
    pub(super) fn open(c: &Compiled, o: &Options) -> Result<Self, String> {
        #[allow(unused_mut)]
        let mut carrier =
            IbexAppCarrier::from_plan(c.plan.clone(), c.bytecode.clone(), o.config.clone())?;
        #[cfg(debug_assertions)]
        if jc_diagnostics(o.mode(), true).unwrap() {
            carrier.engine_mut().record_diagnostics(|source, warning| {
                use std::io::Write;
                let _ = writeln!(
                    std::io::stderr().lock(),
                    "{}",
                    message(19, source, warning, Duration::ZERO)
                );
            });
        }
        o.counts.add(3, 1);
        Ok(Self { carrier })
    }
    pub(super) fn run(&mut self, asked: &Asked, o: &Options) -> Reply {
        let mut op = jc_run(0, 0, true).unwrap();
        let mut kind = CallFailureKind::Unavailable;
        let mut name = asked.source.clone();
        let mut payload = asked.args.clone();
        let mut err = String::new();
        let mut ok = true;
        let mut key = asked.key;
        loop {
            let mut code = 0;
            match op {
                1 | 3 | 4 => {
                    let (a, b): (&[u8], &[u8]) = match op {
                        1 => (name.as_bytes(), &payload),
                        3 => (&payload, &[]),
                        _ => (&[], err.as_bytes()),
                    };
                    let data = [a, b].concat();
                    let mut frame = vec![0; data.len() + 27];
                    let mut dst = vec![0; data.len()];
                    let mut meta = [0; 4];
                    code = jc_frame(
                        op,
                        key,
                        a.len().try_into().unwrap(),
                        &data,
                        &mut frame,
                        &mut dst,
                        &mut meta,
                    )
                    .unwrap();
                    if code == 0 {
                        let split = meta[2] as u32 as usize;
                        key = meta[0];
                        if op == 1 {
                            name = String::from_utf8(dst[..split].to_vec()).unwrap();
                            payload = dst[split..].to_vec();
                        } else {
                            ok = meta[1] != 0;
                            payload = dst[..split].to_vec();
                            err = String::from_utf8(dst[split..].to_vec()).unwrap();
                        }
                    } else {
                        err = wire_error_text(meta);
                    }
                }
                2 => {
                    let before = self.carrier.retire_replacements();
                    let res = self.carrier.invoke_bytes(&name, &payload);
                    let tag = match &res {
                        Ok(_) => 0,
                        Err(RuntimeFault::UnknownExport { .. }) => 8,
                        Err(RuntimeFault::BadArguments { .. }) => 9,
                        Err(_) => 5,
                    };
                    o.counts
                        .add(3, (self.carrier.retire_replacements() - before) as u64);
                    o.counts.add(6, jc_invoked(tag).unwrap().into());
                    ok = res.is_ok();
                    match res {
                        Ok((bytes, _)) => payload = bytes,
                        Err(e) => {
                            let f = e.to_call_failure(&name);
                            kind = f.kind;
                            err = f.message;
                        }
                    }
                }
                5 => {
                    return if ok {
                        Reply::Called(Ok(payload))
                    } else {
                        fail(kind, err)
                    }
                }
                6..=10 => {
                    return fail(
                        CallFailureKind::Unavailable,
                        message(op + 8, &asked.source, &err, Duration::ZERO),
                    )
                }
                _ => unreachable!(),
            }
            op = jc_run(op, code, ok).unwrap();
        }
    }
}
fn wire_error_text([tag, value, limit, _]: [u64; 4]) -> String {
    use exact_data_actor_api::{BudgetError, WireError};
    let field = match tag {
        1 => "max_bytes",
        2 => "max_text",
        3 => "max_alloc_bytes",
        13 => return format!("{:?}", WireError::InvalidUtf8),
        _ => panic!("unexpected wire status {tag}"),
    };
    format!(
        "{:?}",
        WireError::Budget(BudgetError {
            field,
            value: value as usize,
            limit: limit as usize
        })
    )
}
