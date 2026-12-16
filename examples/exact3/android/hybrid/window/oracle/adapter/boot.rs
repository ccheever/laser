        let mut state = [0; 8];
        let mut inputs = [0; 5];
        let bars = [insets.top.to_bits(), insets.right.to_bits(),
                    insets.bottom.to_bits(), insets.left.to_bits()];
        let which = k::ah_window_borrow(
            &mut inputs, &bars, cfg!(exact_native), initial_url.len() as u64,
            kept.map_or(0, |b| b.len() as u64), saved_nav.map_or(0, |b| b.len() as u64),
        ).unwrap();
        let default = [inputs[4] as u8];
        let url = [initial_url, std::str::from_utf8(&default).unwrap()][which as usize];
        let mut op = k::ah_window_new_in_app(
            &mut state, session_id, 1, hook_tag, is_primary, rooted, &inputs,
        ).unwrap();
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
                _ => unreachable!("invalid boot request {op}"),
            };
            op = k::ah_window_resume(
                &mut state, session_id, 1, ticket, op, result.is_err() as i32,
            ).unwrap();
            match op {
                14 => return Ok(session.take().unwrap()),
                13 | 15 => {
                    #[cfg(feature = "ibex-carrier")]
                    let linked = carrier.is_some();
                    #[cfg(not(feature = "ibex-carrier"))]
                    let linked = false;
                    let mut drops = [0; 5];
                    let n = k::ah_window_retire(&state, linked, &mut drops).unwrap();
                    for &slot in &drops[..n as usize] {
                        match slot {
                            #[cfg(feature = "ibex-carrier")]
                            1 => drop(carrier.take().unwrap()),
                            2 => drop(engine.take().unwrap()),
                            3 => drop(session.take().unwrap()),
                            4 => drop(hook.take().unwrap()),
                            5 => drop(payload.take().unwrap()),
                            _ => unreachable!("invalid resource {slot}"),
                        }
                    }
                    assert!(engine.is_none() && session.is_none() && payload.is_none());
                    #[cfg(feature = "ibex-carrier")]
                    assert!(carrier.is_none());
                    if op == 13 {
                        let ticket = state[2];
                        assert_eq!(k::ah_window_resume(&mut state, session_id, 1, ticket, op, 0).unwrap(), 15);
                    }
                    return Err(result.unwrap_err());
                }
                _ => {}
            }
        }
