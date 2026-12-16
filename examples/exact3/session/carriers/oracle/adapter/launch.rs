// One instance per synchronous factory invocation. The handles and all
// completions are local to it and cannot escape into another invocation.
struct LaunchSteps {
    h: [u64; 4],
    op: u32,
}
impl LaunchSteps {
    fn new(kind: u32) -> Self {
        let mut h = [0; 4];
        let op = ses_carrier_begin(&mut h, 1, 1, kind).unwrap();
        assert_ne!(op, 0);
        Self { h, op }
    }
    fn complete<T>(&mut self, result: Result<T, String>, sources: bool) -> Result<T, String> {
        let [session, epoch, serial, _] = self.h;
        self.op = ses_carrier_finish(&mut self.h, session, epoch, serial, result.is_ok(), sources)
            .unwrap();
        assert_ne!(self.op, u32::MAX);
        assert_eq!(self.op == 0, result.is_err());
        result
    }
}

fn start_process(
    begun: crate::Begun,
    ready: crate::Ready,
    verifier: Option<crate::Verifier>,
    carriers: AppCarriers,
    plan: crate::startup::AppPlan,
) {
    start_selected(2, begun, ready, verifier, carriers, plan)
}

fn start_module(
    begun: crate::Begun,
    ready: crate::Ready,
    verifier: Option<crate::Verifier>,
    carriers: AppCarriers,
    plan: crate::startup::AppPlan,
) {
    start_selected(4, begun, ready, verifier, carriers, plan)
}

fn start_selected(
    selection: u32,
    mut begun: crate::Begun,
    ready: crate::Ready,
    verifier: Option<crate::Verifier>,
    mut carriers: AppCarriers,
    plan: crate::startup::AppPlan,
) {
    use crate::startup::AppPlan;
    use exact_core_engine::{Compiled, CoreEngine};
    let mut row = ses_carrier_choice(
        selection,
        u32::from(carriers.module.is_some()),
        u32::from(verifier.is_some()),
    )
    .unwrap();
    let choice = ses_carrier_start(
        &mut row,
        matches!(&plan, AppPlan::Collection(_)),
        u32::from(carriers.collection.is_some()),
    )
    .unwrap();
    let verifier = match (row.verifier, verifier) {
        (0, None) => None,
        (1, Some(v)) => Some(v),
        _ => unreachable!(),
    };
    if choice == 1 {
        assert_eq!(row.operation, 1);
        return crate::startup::start_process_app(begun, ready, verifier, carriers, plan);
    }
    begun.verifier = verifier;
    let app = begun.app.clone().expect("app session");
    let start = || -> Result<(), String> {
        let mut ordinary = match (choice, row.operation, plan) {
            (-1, 0, _) => return Err(message(4, "", "", "")),
            (-2, 1, _) => return Err(message(2, "", "", "")),
            (3, 1, AppPlan::Collection(p)) => {
                return carriers.collection.unwrap()(
                    begun,
                    &ready,
                    &app,
                    p,
                    carriers.module.take().unwrap(),
                )
            }
            (2, 1, AppPlan::Ordinary(plan, map)) => Some((plan, map)),
            _ => unreachable!(),
        };
        let mut flow = LaunchSteps::new(1);
        let (mut compiled, mut engine, mut channel) = (None, None, None);
        loop {
            match flow.op {
                10 => {
                    let (plan, map) = ordinary.take().unwrap();
                    compiled =
                        Some(flow.complete(Compiled::mapped(plan, &map, app.clone()), false)?);
                }
                11 => flow.complete(begun.prepare_dir(), false)?,
                12 => {
                    let c = compiled.as_ref().unwrap();
                    let result = CoreEngine::compiled(c, crate::identity(&app));
                    let sources = result.is_ok() && exact_core_plan::has_app_sources(c.plan());
                    engine = Some(flow.complete(result, sources)?);
                }
                13 => {
                    let bytes = compiled.as_ref().unwrap().plan().encode();
                    channel = Some(flow.complete(
                        module_carrier(&app, bytes, carriers.module.take().unwrap()),
                        false,
                    )?);
                }
                14 => {
                    arm_session(channel.as_ref().unwrap(), begun.tell.clone());
                    flow.complete(Ok(()), false)?;
                }
                15 | 17 => {
                    let _ = ready.send(Ok(()));
                    flow.complete(Ok(()), false)?;
                }
                16 => {
                    begun.run(
                        engine.take().unwrap(),
                        Box::new(move || crate::calling(&app)),
                        channel.take(),
                    );
                    return Ok(());
                }
                18 => {
                    begun.run(
                        engine.take().unwrap(),
                        Box::new(move || crate::core_engine(&app)),
                        None,
                    );
                    return Ok(());
                }
                _ => unreachable!(),
            }
        }
    };
    if let Err(why) = start() {
        let _ = ready.send(Err(why));
    }
}
