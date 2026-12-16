        let mut state = [0; 8];
        let inputs = loan::slots(initial_url, insets, kept, saved_nav);
        let mut op = k::ah_window_new_in_app(
            &mut state, session_id, 1, hook_tag, is_primary, rooted, &inputs,
        ).unwrap();
        let url = if state[4] & 1 != 0 { "/" } else { initial_url };
        let mut engine = None;
        let mut session = None;
        let mut boot = Some(|| crate::core_engine::boot_in_app(
            app.app.clone(), session_id, is_primary, rooted,
            Box::new(crate::CachedMeasure::new(measure)), viewport, wake,
        ));
        let mut hook = Some(before_open);
        let mut payload = Some(ibc);
        #[cfg(feature = "ibex-carrier")]
        let mut carrier = None;
        let mut failure = None;
        loop {
            let ticket = state[2];
            let result: Result<(), String> = match op {
                4 => boot.take().unwrap()()
                    .map(|value| engine = Some(value))
                    .map_err(|r| boot_message(op, 0, &r, "")),
                5 => hook.take().unwrap()(engine.as_mut().unwrap()),
                #[cfg(feature = "ibex-carrier")]
                6 => crate::core_engine::open_ibc_carrier(
                    engine.as_ref().unwrap(), payload.take().unwrap(),
                ).map(|value| carrier = value),
                #[cfg(not(feature = "ibex-carrier"))]
                6 => crate::core_engine::refuse_unlinked_ibc(
                    engine.as_ref().unwrap(), payload.take().unwrap(),
                ),
                #[cfg(exact_native)]
                7 => {
                    let _ = exact_engine_api::InsetViewport::resize_with_insets(
                        engine.as_mut().unwrap(), viewport, insets,
                    );
                    Ok(())
                }
                8 | 9 => {
                    let e = engine.as_mut().unwrap();
                    match op {
                        9 => exact_engine_api::KeptAnswers::open_kept(e, url, kept.unwrap()),
                        _ => e.open(url),
                    }.map(|_| ()).map_err(|r| boot_message(
                        op, r.reason as u32 + 1, &url_named(url), r.fix,
                    ))
                }
                10 => engine.as_mut().unwrap().restore_nav_snapshot(saved_nav.unwrap()),
                11 => {
                    let mut value = Self::from_engine(engine.take().unwrap());
                    #[cfg(feature = "ibex-carrier")]
                    { value.ibex = carrier.take(); }
                    session = Some(value);
                    Ok(())
                }
                12 => {
                    session.as_mut().unwrap().pump_loader(0);
                    Ok(())
                }
                13 => {
                    #[cfg(feature = "ibex-carrier")]
                    drop(carrier.take());
                    drop(engine.take());
                    drop(session.take());
                    Ok(())
                }
                14 => return Ok(session.unwrap()),
                15 => return Err(failure.unwrap()),
                _ => unreachable!("invalid boot request {op}"),
            };
            let next = k::ah_window_resume(
                &mut state, session_id, 1, ticket, op, result.is_err() as i32,
            ).unwrap();
            if state[6] == op as u64 {
                failure = result.err();
            }
            op = next;
        }
