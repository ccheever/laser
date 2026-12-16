// Preserve the public Fn signatures. Each invocation has its own
// application and result slot, both numbered one.
pub fn built() -> Carrying {
    Arc::new(|app| invoke_builder(app, None))
}

fn registered(callback: Carrying) -> Carrying {
    Arc::new(move |app| invoke_builder(app, Some(&callback)))
}

fn invoke_builder(app: &Path, callback: Option<&Carrying>) -> Result<Starts, String> {
    let mut c = ses_carrier_builder(u32::from(callback.is_some())).unwrap();
    let request = ses_carrier_build(&mut c, 1, true).unwrap();
    assert_eq!(
        (
            request.session,
            request.epoch,
            request.serial,
            request.resource
        ),
        (1, 1, 1, 1)
    );
    let result = match request.op {
        1 => exact_engine_carrier::built(app)
            .map(|exe| Box::new(move || Command::new(&exe)) as Starts),
        2 => match (request.payload, callback) {
            (1, Some(call)) => call(app),
            _ => unreachable!(),
        },
        _ => unreachable!(),
    };
    let state = ses_carrier_built(&mut c, request.resource, 1, result.is_ok()).unwrap();
    match (state, c.result, result) {
        (2, 1, Ok(factory)) => Ok(factory),
        (3, 1, Err(why)) => Err(why),
        _ => unreachable!(),
    }
}
