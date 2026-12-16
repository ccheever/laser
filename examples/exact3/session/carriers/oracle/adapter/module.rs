pub(crate) fn module_carrier(
    app: &Path,
    plan: Vec<u8>,
    module: ModuleFactory,
) -> Result<Hostless, String> {
    open_module(app, plan, module, true)
}

fn open_module(
    app: &Path,
    plan: Vec<u8>,
    module: ModuleFactory,
    registered: bool,
) -> Result<Hostless, String> {
    let mut factory = ses_carrier_module(registered, 1).unwrap();
    let mut carried = Hostless::new(Err(message(5, "", "", "")), CarrierStarts::default());
    let inbox = carried.inbox.clone();
    assert!(ses_carrier_new(&mut inbox.lock().h, true).unwrap());
    let callback = ses_carrier_open(&mut factory, 1, 1, 1).unwrap();
    let bytes = match factory.plan {
        0 => Vec::new(),
        1 => plan,
        _ => unreachable!(),
    };
    let result = match (callback, factory.app, factory.notice) {
        (1, 1, 1) => module(app, bytes, Arc::new(move |heard| inbox.put(0, heard))),
        _ => unreachable!(),
    };
    let state = ses_carrier_opened(&mut factory, 1, 1, result.is_ok()).unwrap();
    match (state, factory.result, result) {
        (2, 1, Ok(ask)) => {
            carried.sender = ses_carrier_sender(true, factory.result).unwrap();
            carried.running = Some(Running::Module(ask));
            Ok(carried)
        }
        (3, 1, Err(why)) => Err(why),
        _ => unreachable!(),
    }
}
