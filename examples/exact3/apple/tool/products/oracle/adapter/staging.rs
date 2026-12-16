        // K owns the Swift staging from the SwiftHooks record through the
        // launch sources. Rust performs exactly the effect K asks for and
        // keeps the typed values and returned text it names later.
        let staged_extra: u32 = [
            resident.is_some_and(|(_, _, kind)| kind.draws()),
            canvas_product.is_some_and(|c| c.clock),
            canvas_product.is_some_and(|c| c.fixture),
            own.packages.calls,
            own.clipboard_writer,
            transport,
            !hosts.app_fonts.is_empty(),
            !plan.fetches.is_empty(),
            !plan.route_splits.is_empty(),
        ].iter().enumerate().map(|(i, &b)| (b as u32) << i).sum::<u32>()
            | (match products::tag(&action) { 9 => 1, 2 => 2, _ => 0 }) << 9
            | 1 << 11;
        let assembled = outcome[0];
        let mut stage_answers: Vec<u32> = Vec::new();
        let mut stage_returned: Vec<(String, String)> = Vec::new();
        let mut stage_failure: Option<String> = None;
        let mut stage_requests = vec![0u32; 512];
        let mut stage_outcome = [0u64; 1];
        let mut stage_payload = vec![0u8; 1024];
        let mut hooks: Option<swift_hooks::SwiftHooks> = None;
        let mut delivered: Option<swift_hooks::DeliveryHooks> = None;
        let mut authed: Option<String> = None;
        let mut owner = Some(owner);
        let mut prefix: &'static str = "";
        let staged = loop {
            let packed = k::at_products_staging(context, lattice, host_word, assembled, more, staged_extra,
                app.as_bytes(), &stage_answers, &mut stage_requests, &mut stage_payload, &mut stage_outcome).unwrap();
            if packed < 0 {
                stage_payload.resize(usize::try_from(-packed).unwrap(), 0);
                continue;
            }
            let packed = packed as u64;
            if packed >> 32 & 255 != 1 {
                break packed;
            }
            let at = (packed >> 40) as usize - 1;
            assert_eq!(at, stage_answers.len());
            let (id, args) = (stage_requests[2 * at], stage_requests[2 * at + 1]);
            let arg = |i: u32| args >> i & 1 != 0;
            let text = stage_payload[..(packed & 0xffff_ffff) as usize].to_vec();
            let mut pair = (String::new(), String::new());
            let mut fail = |e: String| { stage_failure = Some(e); 1u32 << 31 };
            let named = |t: &str| -> String {
                let t = t.strip_prefix("\u{1}q").unwrap();
                let (n, part) = t.split_once('.').map_or((t, None), |(n, p)| (n, Some(p)));
                let r = &stage_returned[n.parse::<usize>().unwrap()];
                match part { None | Some("0") => r.0.clone(), Some("1") => r.1.clone(), _ => unreachable!() }
            };
            let place = |p: &str| match p.split_once('/') {
                Some(("@out", rest)) => out.join(rest),
                Some(("@bundle", rest)) => bundle.join(rest),
                _ => root().join(p),
            };
            let answer = match id {
                110 => {
                    let r = &text;
                    hooks = Some(/* RECORD */);
                    0
                }
                120 => crate::selection::spring_links(&plan) as u32,
                121 => crate::selection::drag_links(&plan) as u32,
                122 => crate::selection::local_drops(&plan) as u32,
                123 => images::uses_edges(&plan) as u32,
                124 => images::uses_symbol_paint(&plan) as u32,
                125 => own.has_tier2_stress_lab() as u32,
                126 => {
                    assert_eq!(args, delivery_json.is_some() as u32 | (origin.is_some() as u32) << 1
                        | (origin.as_ref().is_some_and(|o| o.account.is_some()) as u32) << 2 | (probe.is_some() as u32) << 3);
                    delivered = Some(delivery::hooks(&delivery_json, &origin, probe));
                    0
                }
                127 => { authed = auth.as_deref().map(auth::hooks); 0 }
                128 => {
                    hooks.as_mut().unwrap().configure_window_hosts(&plan, arg(0), arg(1), arg(2), arg(3), arg(4));
                    0
                }
                129 => hooks.as_ref().unwrap().has_acceptance() as u32,
                130 => { hooks.as_mut().unwrap().select_header_search(arg(0), &mut sources); 0 }
                131 => { hooks.as_mut().unwrap().select_chrome_badges(arg(0), &mut sources); 0 }
                132 => crate::selection::native_property(&plan, &[exact_schema::PropId::ContextPopover]) as u32,
                133 => {
                    swift_hooks::window_hooks::select_menus(&mut registry, &mut sources, arg(0), arg(1), arg(2), arg(3));
                    0
                }
                134 => crate::selection::pinned_headers(&plan) as u32,
                135 => {
                    let h = hooks.as_mut().unwrap();
                    h.pinned_headers = arg(0);
                    h.emit(&mut registry);
                    0
                }
                136 => own.select_haptic_commands(&plan, hooks.as_ref().unwrap()) as u32,
                137 => {
                    prefix = haptics::action_prefix(origin.as_ref(), selected_inputs, worker_engine);
                    pair.0 = prefix.to_owned();
                    0
                }
                138 => {
                    hooks.as_mut().unwrap().select_foreground_blur(&plan, arg(0), &mut registry, &mut sources);
                    0
                }
                139 => {
                    assert_eq!(named(std::str::from_utf8(&text).unwrap()), prefix);
                    clipboard::link(prefix, &mut header, &mut registry, &mut sources);
                    0
                }
                140 => haptics::link_press(&plan, arg(0), &mut registry, &mut sources) as u32,
                141 => {
                    assert_eq!(arg(0), !text.is_empty());
                    haptics.link(arg(0).then_some(prefix), arg(1), &mut header, &mut registry, &mut sources);
                    0
                }
                142 => account_origin::transport(arg(0), origin.as_ref()) as u32,
                143 => { pair.0 = swift_hooks::launch_hooks(arg(0), arg(1), arg(2), arg(3), arg(4)); 0 }
                146 => match map.development_table(&bytes, if arg(0) { app_dir } else { &root() }) {
                    Ok(t) => { pair.0 = t; 0 }
                    Err(e) => fail(e.to_string()),
                },
                148 => match map.selection_table(&bytes, app_dir) {
                    Ok(t) => { pair.0 = t; 0 }
                    Err(e) => fail(e.to_string()),
                },
                150 => crate::selection::drag_assets(&plan) as u32,
                151 => match images::refresh_assets(&bundle, app_dir, arg(0)) {
                    Ok(()) => 0,
                    Err(e) => fail(e.to_string()),
                },
                152 => match haptics.stage(&bundle) {
                    Ok(()) => 0,
                    Err(e) => fail(e.to_string()),
                },
                153 => place(std::str::from_utf8(&text).unwrap()).exists() as u32,
                154 => { let _ = fs::remove_file(place(std::str::from_utf8(&text).unwrap())); 0 }
                155 => match exact_apple_stamp::plist::serialize_custom_font_stacks(&plan) {
                    Some(t) => { pair.0 = t; 1 }
                    None => 0,
                },
                157 => match delivery::stage_bundle_assets(&bundle, app_dir, delivery_json.as_deref(), origin.as_ref(),
                        &bytes, ibex_carrier) {
                    Ok(()) => 0,
                    Err(e) => fail(e.to_string()),
                },
                159 => { pair = scene_headers::scene_headers(arg(0), arg(1), arg(2), arg(3), arg(4), arg(5)); 0 }
                162 => match motion::emit_wire_sources(&out, arg(0), arg(1), arg(2), &mut sources) {
                    Ok(()) => 0,
                    Err(e) => fail(e.to_string()),
                },
                163 => {
                    let carrier = match args >> 2 {
                        0 => None,
                        1 => Some("exact_worker_"),
                        code => {
                            let s = selected_inputs.unwrap();
                            assert_eq!(code - 2, s.clock as u32 | (s.shown as u32) << 1);
                            Some(s.prefix())
                        }
                    };
                    match transport::select(&plan, &out, &sdk, &triple, arg(0), carrier, arg(1), &mut sources) {
                        Ok(()) => 0,
                        Err(e) => fail(e.to_string()),
                    }
                }
                164 => { swift_hooks::attach_navigation_hosts(arg(0), arg(1), arg(2), &root(), &mut sources); 0 }
                165 => {
                    swift_hooks::attach_development_sources(arg(0), arg(1), arg(2), arg(3), app, &root(), &mut sources);
                    0
                }
                166 => {
                    assert_eq!(arg(1), audit_launch.is_some());
                    match publication::add_launch_sources(&mut sources, &out, options, arg(0), audit_launch) {
                        Ok(()) => 0,
                        Err(e) => fail(e.to_string()),
                    }
                }
                200 => { sources.push(place(std::str::from_utf8(&text).unwrap())); 0 }
                202 => { registry += &named(std::str::from_utf8(&text).unwrap()); 0 }
                203 => {
                    let text = std::str::from_utf8(&text).unwrap();
                    let (path, content) = text.split_once('\n').unwrap();
                    let content = match content {
                        "\u{1}header" => header.clone(),
                        "\u{1}registry" => registry.clone(),
                        c if c.starts_with('\u{1}') => named(c),
                        c => c.to_owned(),
                    };
                    match fs::write(place(path), content) {
                        Ok(()) => 0,
                        Err(e) => fail(e.to_string()),
                    }
                }
                _ => unreachable!("staging effect {id}"),
            };
            stage_returned.push(pair);
            stage_answers.push(answer);
        };
        if staged >> 32 & 255 == 2 {
            return Err(stage_failure.take().unwrap().into());
        }
        assert_eq!(staged >> 32 & 255, 0);
        has_acceptance = stage_outcome[0] & 1 != 0;
        launch_marks = stage_outcome[0] >> 1 & 1 != 0;
    } else {
        // Without a compiled plan K asks for the reference source and the
        // launch sources only.
        let context = resident.is_some() as u32 | (development as u32) << 8 | (simulator as u32) << 9;
        let extra = (match products::tag(&action) { 9 => 1, 2 => 2, _ => 0 }) << 9;
        let mut answers: Vec<u32> = Vec::new();
        let mut requests = vec![0u32; 8];
        let mut payload = vec![0u8; 64];
        let mut word = [0u64; 1];
        let mut failure: Option<String> = None;
        let staged = loop {
            let packed = k::at_products_staging(context, 0, 0, 0, 0, extra, app.as_bytes(), &answers,
                &mut requests, &mut payload, &mut word).unwrap() as u64;
            if packed >> 32 & 255 != 1 {
                break packed;
            }
            let at = (packed >> 40) as usize - 1;
            let (id, args) = (requests[2 * at], requests[2 * at + 1]);
            let text = std::str::from_utf8(&payload[..(packed & 0xffff_ffff) as usize]).unwrap();
            let answer = match id {
                200 => { sources.push(root().join(text)); 0 }
                166 => {
                    assert_eq!(args, (audit_launch.is_some() as u32) << 1);
                    match publication::add_launch_sources(&mut sources, &out, options, false, audit_launch) {
                        Ok(()) => 0,
                        Err(e) => { failure = Some(e.to_string()); 1u32 << 31 }
                    }
                }
                _ => unreachable!("reference effect {id}"),
            };
            answers.push(answer);
        };
        if staged >> 32 & 255 == 2 {
            return Err(failure.take().unwrap().into());
        }
        assert_eq!(staged >> 32 & 255, 0);
    }
