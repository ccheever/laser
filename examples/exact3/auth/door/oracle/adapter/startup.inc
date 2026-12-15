        let (mut opened, mut session, mut slot) = (None, None, None);
        let mut id = [0; 16];
        let mut failure = None;
        let mut last = 0;
        loop {
            last = ad_bindings::ad_startup(last, failure.is_some()).unwrap();
            match last {
                0 => return Err(failure.unwrap()),
                1 => match CollectionPlan::decode_with_account(&config.envelope, Admission::Open, config.read) {
                    Ok(plan) => opened = Some(plan),
                    Err(e) => failure = Some(e.to_string()),
                },
                2 => {
                    let mut reason = [0; 128];
                    let account = opened.as_ref().unwrap().account_partition().is_some();
                    let n = ad_bindings::ad_open(account, &mut reason).unwrap() as usize;
                    if n != 0 {
                        failure = Some(String::from_utf8(reason[..n].to_vec()).unwrap());
                    }
                }
                3 => {
                    let store = Rc::new(RefCell::new(Slot::Record(None)));
                    let transport = Deferred(store.clone());
                    slot = Some(store);
                    match AuthSessionController::new(config.auth.clone(), backend, transport) {
                        Ok(controller) => session = Some(controller),
                        Err(e) => failure = Some(e.to_string()),
                    }
                }
                4 => if getrandom::fill(&mut id).is_err() {
                    failure = Some(AuthError::RandomUnavailable.to_string());
                },
                5 => if let Err(e) = session.as_mut().unwrap().load_initial() {
                    failure = Some(e.to_string());
                },
                6 => break,
                _ => unreachable!(),
            }
        }
        let (opened, controller, slot) = (opened.unwrap(), session.unwrap(), slot.unwrap());
