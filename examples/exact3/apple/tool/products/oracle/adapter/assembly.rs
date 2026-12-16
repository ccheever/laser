        // K owns the Swift assembly from the registry selection through
        // TestIdentifiers. Rust performs exactly the effect K asks for and
        // keeps the typed values and returned text it names later.
        let more: u32 = [
            !app_worlds.is_empty(), own.is_tier2(), probe.is_some(),
            matches!(action, BuildAction::LinkImageFieldProbe),
            origin.as_ref().is_some_and(|o| o.account.is_some()),
            canvas_product.is_some_and(|p| p.secure_field), owner.enabled, image_events.any(),
        ].iter().enumerate().map(|(i, &b)| (b as u32) << i).sum();
        let lattice = word[0];
        let mut header = String::new();
        let mut registry = String::new();
        let mut steps: Vec<u32> = Vec::new();
        let mut returned: Vec<(String, String)> = Vec::new();
        let mut step_failure: Option<String> = None;
        let mut fixtures_text = String::new();
        let mut selected_found: Option<captured_inputs::CapturedInputs> = None;
        let mut step_requests = vec![0u32; 512];
        let mut outcome = [0u64; 1];
        let mut payload = vec![0u8; 1024];
        let finished = loop {
            let packed = k::at_products_assembly(context, more, lattice, host_word, app.as_bytes(), &steps,
                &mut step_requests, &mut payload, &mut outcome).unwrap();
            if packed < 0 {
                payload.resize(usize::try_from(-packed).unwrap(), 0);
                continue;
            }
            let packed = packed as u64;
            if packed >> 32 & 255 != 1 {
                break packed;
            }
            let at = (packed >> 40) as usize - 1;
            assert_eq!(at, steps.len());
            let (id, args) = (step_requests[2 * at], step_requests[2 * at + 1]);
            let arg = |i: u32| args >> i & 1 != 0;
            let text = std::str::from_utf8(&payload[..(packed & 0xffff_ffff) as usize]).unwrap().to_owned();
            let inputs = |present: u32| arg(present).then_some(captured_inputs::CapturedInputs {
                clock: arg(present + 1),
                shown: arg(present + 2),
            });
            let mut pair = (String::new(), String::new());
            let mut fail = |e: String| { step_failure = Some(e); 1u32 << 31 };
            let named = |t: &str| -> String {
                let t = t.strip_prefix('\u{1}').unwrap();
                match t {
                    "InlineParagraph" => include_str!("../../swift/InlineParagraph.swift").to_owned(),
                    "WORKER_ENGINE_C_HEADER" => swift_hooks::WORKER_ENGINE_C_HEADER.to_owned(),
                    _ => {
                        let t = t.strip_prefix('q').unwrap();
                        let (n, part) = t.split_once('.').map_or((t, None), |(n, p)| (n, Some(p)));
                        let r = &returned[n.parse::<usize>().unwrap()];
                        match part { None | Some("0") => r.0.clone(), Some("1") => r.1.clone(), _ => unreachable!() }
                    }
                }
            };
            let answer = match id {
                200 => {
                    sources.push(match text.strip_prefix("@out/") {
                        Some(rest) => out.join(rest),
                        None => root().join(&text),
                    });
                    0
                }
                201 | 202 => {
                    let t = if text.starts_with('\u{1}') { named(&text) } else { text.clone() };
                    if id == 201 { header += &t } else { registry += &t }
                    0
                }
                60 => match crate::selection::swift_origin_registry(&origin.as_ref().unwrap().envelope) {
                    Ok((p, router)) => { pair = p; router as u32 }
                    Err(e) => fail(e.to_string()),
                },
                61 => crate::selection::reports(&plan) as u32,
                62 => match prebuilt::registry(arg(0), arg(1), &bytes) {
                    Ok((p, router)) => { pair = p; router as u32 }
                    Err(e) => fail(e.to_string()),
                },
                63 => match own.register(&plan, arg(0), arg(1), arg(2), arg(3), &mut header, &mut registry) {
                    Ok(()) => 0,
                    Err(e) => fail(e.to_string()),
                },
                64 => publication::supports_multiple_scenes(&plan) as u32,
                65 => crate::selection::appearance(&plan) as u32,
                66 => crate::selection::emits_paint(&plan) as u32,
                67 => crate::selection::text_styles(&plan) as u32,
                68 => { swift_link::text_sources(&mut sources, arg(0), arg(1), &plan, arg(2)); 0 }
                69 => match crate::selection::required_links(&bytes) {
                    Ok(links) => links.requests.is_some() as u32 | (links.transport.is_some() as u32) << 1,
                    Err(e) => fail(e.to_string()),
                },
                71 => crate::selection::native(&plan, "Scroll") as u32,
                72 => crate::selection::clock(&plan) as u32,
                73 => {
                    selected_found = captured_inputs::CapturedInputs::for_plan(&plan, arg(0), arg(1), arg(2), arg(3));
                    selected_found.map_or(0, |s| 1 | (s.clock as u32) << 1 | (s.shown as u32) << 2)
                }
                74 => app_dir.join("app.ibc").is_file() as u32,
                75 => swift_hooks::worker_engine_enabled(arg(0), arg(1), arg(2), arg(3), arg(4), arg(5), arg(6),
                    arg(7), arg(8), arg(9), arg(10), arg(11), arg(12), app_dir) as u32,
                76 => own.packages.selected() as u32,
                48 => crate::selection::native_hints(&plan) as u32,
                78 => crate::selection::requires_label_breaks(&plan) as u32,
                79 => { own.emit_image_sizes(arg(0), inputs(1), arg(4), &mut header, &mut registry); 0 }
                80 => { captured_inputs::CapturedInputs { clock: arg(0), shown: arg(1) }.emit_worlds(&mut header, &mut registry); 0 }
                81 => {
                    captured_inputs::CapturedInputs { clock: arg(0), shown: arg(1) }.emit(&mut header, &mut registry,
                        captured_inputs::LinkSelection {
                            native: arg(2), reports: arg(3), development: arg(4), inspect: arg(5),
                            companion: arg(6), accessible: arg(7), navigation: arg(8),
                            core_in_app: arg(9), styled: arg(10), worker: arg(11),
                        });
                    0
                }
                82 => { origin_product::identifiers(&mut header, &mut registry); 0 }
                83 => { captured_inputs::CapturedInputs { clock: arg(0), shown: arg(1) }.emit_identifiers(&mut header, &mut registry, arg(2)); 0 }
                84 => {
                    let mut create = text.clone();
                    dialogs.unwrap().emit(&mut create, &mut header, &mut registry);
                    match &create[text.len()..] { "" => 0, "_dialogs" => 1, "_back_guards" => 2, s => unreachable!("{s}") }
                }
                85 => match list_fixtures(app_dir) {
                    Ok(t) => { fixtures_text = t; 0 }
                    Err(e) => fail(e.to_string()),
                },
                86 => match fs::write(bundle.join("fixtures.json"), &fixtures_text) {
                    Ok(()) => 0,
                    Err(e) => fail(e.to_string()),
                },
                87 => match images::image_api() {
                    Ok(p) => { pair = p; 0 }
                    Err(e) => fail(e.to_string()),
                },
                88 => { images::attach_sources(&mut sources, arg(0)); 0 }
                89 => { canvas_product.unwrap().emit_clock(&mut header, &mut registry); 0 }
                90 => {
                    let account = origin.as_ref().and_then(|origin| origin.account.as_deref());
                    assert_eq!((probe.is_some(), account.is_some()), (arg(2), arg(3)));
                    origin_product::startup(&mut header, &mut registry, &mut sources, arg(0), arg(1), probe, account);
                    0
                }
                91 => {
                    let (create, measure) = text.split_once('\n').unwrap();
                    pair.0 = swift_hooks::create_app_session(create, measure, arg(0));
                    0
                }
                92 => crate::selection::heading(&plan) as u32,
                93 => crate::selection::native(&plan, "Button") as u32,
                94 => crate::selection::native(&plan, "Pressable") as u32,
                95 => {
                    sharing::emit(inputs(0), sharing::Commands {
                        field_drain: arg(3), share: arg(4), reveal: arg(5), scheme: arg(6), open_url: arg(7),
                    }, &mut sources, &mut header, &mut registry);
                    0
                }
                96 => crate::selection::field_completion(&plan) as u32,
                97 => crate::selection::autofocus(&plan) as u32,
                98 => crate::selection::secure_field_text(&plan) as u32,
                99 => {
                    let prefix = (args & 3 != 0).then(|| origin.as_ref().unwrap().view_prefix());
                    assert_eq!(args & 3 == 2, prefix == Some("exact_account_view_"));
                    captured_inputs::emit_field_entries(&mut sources, &mut header, &mut registry,
                        captured_inputs::FieldEntries {
                            origin: prefix, canvas: arg(2), selected: inputs(3), companion: arg(6),
                            submit: arg(7), completion: arg(8), commands: arg(9), autofocus: arg(10),
                            image_queue_probe: arg(11), secure: arg(12), shown: arg(13),
                        });
                    0
                }
                103 => {
                    captured_inputs::emit_installers(&mut header, &mut registry, arg(0), arg(1),
                        [arg(2), arg(3), arg(4), arg(5), arg(6)]);
                    0
                }
                104 => match fs::write(out.join("SceneAccessibility.swift"),
                        if arg(0) { exact_scene_images::ACCESSIBILITY_SWIFT } else { exact_scene::ACCESSIBILITY_SWIFT }) {
                    Ok(()) => 0,
                    Err(e) => fail(e.to_string()),
                },
                105 => {
                    let (ibex, raster) = swift_hooks::attach_optional_bridges(app_dir,
                        (arg(0), arg(1), arg(2), arg(3), arg(4)), &root(), &mut header, &mut sources);
                    ibex as u32 | (raster as u32) << 1
                }
                106 => { own.set_ibex_carrier(arg(0)); 0 }
                107 => match delivery::prepare(app_dir, &mut header, &mut sources) {
                    Ok(d) => { let a = d.is_some() as u32; delivery_json = d; a }
                    Err(e) => fail(e.to_string()),
                },
                108 => match auth::prepare(&manifest, &mut header, &mut sources) {
                    Ok(a) => { let b = a.is_some() as u32; auth = a; b }
                    Err(e) => fail(e.to_string()),
                },
                _ => unreachable!("assembly effect {id}"),
            };
            returned.push(pair);
            steps.push(answer);
        };
        match finished >> 32 & 255 {
            0 => {}
            2 => return Err(step_failure.take().unwrap().into()),
            3 => return Err(std::str::from_utf8(&payload[..(finished & 0xffff_ffff) as usize]).unwrap().to_owned().into()),
            _ => unreachable!(),
        }
        let g = |i: u32| outcome[0] >> i & 1 != 0;
        navigation = g(0);
        multiple_scenes = g(1);
        appearance = g(2);
        box_paint = g(3);
        routed_paint = g(4);
        text_styles = g(5);
        typography = g(6);
        request_catalogue = g(7);
        reports = g(8);
        scroll = g(9);
        clock = g(10);
        image_reports = g(11);
        let worker_engine = g(12);
        input_catalogue = g(13);
        heading = g(14);
        button = g(15);
        let scroll_touch = g(16);
        ibex_carrier = g(17);
        let row_raster = g(18);
        let image_accessibility_acceptance = g(22);
        assert_eq!((g(19), g(20)), (delivery_json.is_some(), auth.is_some()));
        selected_inputs = g(32).then_some(captured_inputs::CapturedInputs { clock: g(33), shown: g(34) });
        if let (Some(a), Some(b)) = (selected_inputs, selected_found) {
            assert_eq!((a.clock, a.shown), (b.clock, b.shown));
        }
