// Single-use slots for the registered Contract, carrier and engine providers.
use super::*;
use origin::PreparedCollection;

pub(super) enum AppPlan {
    Ordinary(exact_plan::Plan, contract::SourceMap),
    Collection(PreparedCollection),
}

// K owns publication and reuse. Only the opaque typed loan lives here.
#[derive(Default)]
pub(super) struct SuitePlan {
    saved: std::cell::Cell<k::SesAppPlan>,
    objects: std::cell::RefCell<Option<(exact_plan::Plan, contract::SourceMap)>>,
}
impl SuitePlan {
    pub(super) fn new() -> Self {
        Self::default()
    }
}
type Chosen<'a> = (
    Hosts,
    Option<&'a SuitePlan>,
    Option<test_faults::Faults>,
    Option<PathBuf>,
    CompileMode,
);

pub fn start_app(
    dir: &Path,
    app: &Path,
    hosts: Hosts,
    carrying: Carrying,
) -> Result<Started, String> {
    begin_prepared(Some(app), dir, hosts, move |app| {
        let carriers = AppCarriers::from(carrying);
        let frame =
            k::ses_start_app(1, 1, 1, carriers.prepare_collection.is_some() as u32).unwrap();
        let (start, plan) = prepare(
            frame,
            app.unwrap(),
            None,
            None,
            CompileMode::Development,
            &carriers,
        )?;
        Ok(move |begun, ready| start(begun, ready, None, carriers, plan))
    })
}

pub fn start_app_verifying(
    dir: &Path,
    app: &Path,
    hosts: Hosts,
    carrying: impl Into<AppCarriers>,
    verifier: Option<Verifier>,
) -> Result<Started, String> {
    begin_prepared(Some(app), dir, hosts, move |app| {
        let carriers = carrying.into();
        let frame =
            k::ses_start_app_verifying(1, 1, 1, carriers.prepare_collection.is_some() as u32)
                .unwrap();
        let (start, plan) = prepare(
            frame,
            app.unwrap(),
            None,
            None,
            CompileMode::Development,
            &carriers,
        )?;
        Ok(move |begun, ready| start(begun, ready, verifier, carriers, plan))
    })
}

pub fn start_app_with_data(
    dir: &Path,
    app: &Path,
    hosts: Hosts,
    carrying: Carrying,
    data: Option<PathBuf>,
) -> Result<Started, String> {
    begin_prepared(Some(app), dir, hosts, move |app| {
        let carriers = AppCarriers::from(carrying);
        let frame = k::ses_start_app_with_data(
            1,
            1,
            1,
            data.is_some() as u32,
            carriers.prepare_collection.is_some() as u32,
        )
        .unwrap();
        let (start, plan) = prepare(
            frame,
            app.unwrap(),
            None,
            data,
            CompileMode::Development,
            &carriers,
        )?;
        Ok(move |begun, ready| start(begun, ready, None, carriers, plan))
    })
}

pub(super) fn start_chosen(
    dir: &Path,
    app: &Path,
    (hosts, suite, faults, data, mode): Chosen<'_>,
    carrying: Carrying,
    calls: fn(&CoreEngine, &Path) -> bool,
) -> Result<Started, String> {
    begin_prepared(Some(app), dir, hosts, move |app| {
        let carriers = AppCarriers::from(carrying);
        let frame = k::ses_start_chosen(
            1,
            1,
            1,
            mode as u32,
            suite.is_some() as u32,
            data.is_some() as u32,
            carriers.prepare_collection.is_some() as u32,
        )
        .unwrap();
        let (_, plan) = prepare(frame, app.unwrap(), suite, data, mode, &carriers)?;
        Ok(move |begun, ready| {
            start_process(begun, ready, None, faults, mode, carriers, plan, calls)
        })
    })
}

fn completion(q: k::SesRequest) -> k::SesCompletion {
    k::SesCompletion {
        session: q.session,
        epoch: q.epoch,
        serial: q.serial,
        ..Default::default()
    }
}

fn prepare(
    mut frame: k::SesLaunchFrame,
    app: &Path,
    suite: Option<&SuitePlan>,
    mut data: Option<PathBuf>,
    mode: CompileMode,
    carriers: &AppCarriers,
) -> Result<(carried::AppStartup, AppPlan), String> {
    let mut start: carried::AppStartup = start_process_app;
    let mut plan = None;
    let mut failure = None;
    loop {
        let q = frame.request;
        let mut c = completion(q);
        match q.op {
            1 => match (carriers.select_startup)(app) {
                Ok(value) => start = value,
                Err(e) => failure = Some(e),
            },
            2 | 6 => {
                let suite = suite.unwrap();
                let mut saved = suite.saved.get();
                match k::ses_launch_suite(&mut frame, &mut saved).unwrap() {
                    1 | 4 => {}
                    2 => {
                        let loan = suite.objects.borrow();
                        let (p, m) = loan.as_ref().unwrap();
                        plan = Some(AppPlan::Ordinary(p.clone(), m.clone()));
                    }
                    3 => {
                        let Some(AppPlan::Ordinary(p, m)) = &plan else {
                            unreachable!()
                        };
                        suite.objects.replace(Some((p.clone(), m.clone())));
                        suite.saved.set(saved);
                    }
                    _ => unreachable!(),
                }
                continue;
            }
            3 | 4 => {
                let entry = crate::test_driver::entry(app);
                let compiled = match q.op {
                    3 => contract::compile_path_mapped(&entry),
                    4 => contract::compile_path_for_verification(&entry),
                    _ => unreachable!(),
                };
                match compiled {
                    Ok((p, m)) => {
                        plan = Some(AppPlan::Ordinary(p, m));
                        c.resource = 1;
                        c.payload = 1;
                    }
                    Err(e) => {
                        c.status =
                            k::ses_launch_compile_status(&e.id.as_bytes()[..e.id.len().min(22)])
                                .unwrap();
                        failure = Some(e.to_string());
                    }
                }
            }
            5 => {
                failure = None;
                let location = if q.payload != 0 { data.take() } else { None };
                match (carriers.prepare_collection.unwrap())(app, location, mode) {
                    Ok(p) => {
                        plan = Some(AppPlan::Collection(p));
                        c.resource = 1;
                    }
                    Err(e) => failure = Some(e),
                }
            }
            7 => return Ok((start, plan.unwrap())),
            8 => return Err(carried::COLLECTION_LINK.into()),
            9 => return Err(failure.unwrap()),
            _ => unreachable!(),
        }
        if failure.is_some() {
            c.status = c.status.max(1);
            c.payload = 1;
        }
        assert!(k::ses_launch_resume(&mut frame, &c).unwrap());
    }
}

pub(super) fn start_process_app(
    begun: Begun,
    ready: Ready,
    verifier: Option<Verifier>,
    carriers: AppCarriers,
    plan: AppPlan,
) {
    start_process(
        begun,
        ready,
        verifier,
        None,
        CompileMode::Development,
        carriers,
        plan,
        app_calls,
    )
}

pub(super) fn app_calls(plain: &CoreEngine, _: &Path) -> bool {
    k::ses_app_calls(plain.own_app_sources().len() as u64).unwrap()
}

fn start_process(
    mut begun: Begun,
    ready: Ready,
    verifier: Option<Verifier>,
    faults: Option<test_faults::Faults>,
    mode: CompileMode,
    carriers: AppCarriers,
    plan: AppPlan,
    calls: fn(&CoreEngine, &Path) -> bool,
) {
    let app = begun.app.clone().unwrap();
    drop(carriers.module);
    let input = k::SesBegun {
        app: 1,
        verifier: verifier.is_some() as u32,
        faults: faults.is_some() as u32,
        mode: mode as u32,
        directory: 1,
        hosts: 1,
        inbox: 1,
        ending: 1,
    };
    let tag = matches!(&plan, AppPlan::Collection(_)) as u32;
    let desc = k::SesAppPlan {
        tag,
        plan: 1,
        source_map: 1 - tag,
    };
    let mut frame =
        k::ses_start_process(1, 2, &input, desc, carriers.origin.is_some() as u32).unwrap();
    begun.verifier = verifier;
    begun.test_faults = faults;
    begun.compile_mode = mode;
    let mut pending = Some(plan);
    let mut mapped: Option<Compiled> = None;
    let mut engine = None;
    let mut channel = None;
    let mut failure = None;
    loop {
        let q = frame.request;
        let mut c = completion(q);
        match q.op {
            10 => {
                let AppPlan::Collection(p) = pending.take().unwrap() else {
                    unreachable!()
                };
                return (carriers.origin.unwrap())(begun, ready, &app, p, carriers.process);
            }
            11 => {
                let AppPlan::Ordinary(p, m) = pending.take().unwrap() else {
                    unreachable!()
                };
                match Compiled::mapped(p, &m, app.clone()) {
                    Ok(value) => mapped = Some(value),
                    Err(e) => failure = Some(e),
                }
            }
            12 => match mode.start(mapped.as_ref().unwrap(), identity(&app)) {
                Ok(value) => engine = Some(value),
                Err(e) => failure = Some(e),
            },
            13 => failure = begun.prepare_dir().err(),
            14 => c.payload = calls(engine.as_ref().unwrap(), &app) as u32,
            15 => c.payload = app.join("app.ts").is_file() as u32,
            16 => c.payload = app.join("data/Cargo.toml").is_file() as u32,
            17 => match carried::inline_ibex_carrier(
                &app,
                mapped.as_ref().unwrap().plan().encode(),
                begun.tell.clone(),
            ) {
                Ok(value) => channel = Some(value),
                Err(e) => failure = Some(e),
            },
            18 => channel = Some(carry((carriers.process)(&app), begun.tell.clone())),
            19 => {
                drop(mapped.take());
                c.status = ready.send(Ok(())).is_err() as u32;
            }
            20 => {
                return begun.run(
                    engine.unwrap(),
                    Box::new(move || mode.engine(&app)),
                    channel,
                )
            }
            21 => return drop(ready.send(Err(failure.unwrap()))),
            22 => return drop(ready.send(Err(carried::COLLECTION_LINK.into()))),
            _ => unreachable!(),
        }
        if failure.is_some() {
            c.status = 1;
            c.payload = 1;
        }
        assert!(k::ses_launch_resume(&mut frame, &c).unwrap());
    }
}
