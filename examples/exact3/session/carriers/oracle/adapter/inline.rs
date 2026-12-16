pub(crate) fn inline_ibex_carrier(
    app: &Path,
    plan_bytes: Vec<u8>,
    tell: std::sync::mpsc::Sender<crate::Msg>,
) -> Result<Hostless, String> {
    let mut steps = LaunchSteps::new(2);
    let mut source: Option<String> = None;
    let mut bytes = None;
    let mut plan = Some(plan_bytes);
    let mut worker: Option<exact_js_ibex::IbexCarrierWorker> = None;
    let mut channel = None;
    loop {
        match steps.op {
            20 => {
                source = Some(
                    steps.complete(
                        std::fs::read_to_string(app.join("app.ts"))
                            .map_err(|e| message(0, "read app.ts", &e.to_string(), "")),
                        false,
                    )?,
                )
            }
            21 => {
                let compiled =
                    exact_js_ibex_compile::compile_module("app.ts", source.as_deref().unwrap())
                        .map_err(|e| message(0, "compile app.ts", &e.to_string(), ""));
                bytes = Some(steps.complete(compiled, false)?.bytes);
            }
            22 => {
                worker = Some(steps.complete(
                    exact_js_ibex::IbexCarrierWorker::start(
                        plan.take().unwrap(),
                        bytes.take().unwrap(),
                        exact_js_api::EngineConfig::default(),
                        "exact-test-ibex",
                    ),
                    false,
                )?);
            }
            23 => {
                let w = Arc::new(worker.take().unwrap());
                let factory: ModuleFactory = Box::new(move |_, _, hear| {
                    Ok(Box::new(move |asked: Asked| {
                        let reply = w.call(asked.source, asked.args);
                        hear(Heard::Answered(exact_engine_carrier::Answered {
                            key: asked.key,
                            reply,
                        }));
                    }))
                });
                channel =
                    Some(steps.complete(open_module(app, Vec::new(), factory, false), false)?);
            }
            24 => {
                arm_session(channel.as_ref().unwrap(), tell.clone());
                steps.complete(Ok(()), false)?;
            }
            25 => return Ok(channel.take().unwrap()),
            _ => unreachable!(),
        }
    }
}
