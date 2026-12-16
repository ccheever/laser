        // K owns the lattice from the vector bake through every_row. Rust
        // performs each requested provider call once, keeps its typed
        // result and returns one answer word.
        let mut vector_data = vector_data;
        let cp = |f: fn(&canvas::CanvasProduct) -> bool| canvas_product.is_some_and(f);
        let context: u32 = [
            resident.is_some(), own.is_dynamic_core(), native_hints, canvas,
            cp(|p| p.images), cp(|p| p.field_events), origin.is_some(), own.is_core(),
            development, simulator, vector_data.is_some(), cp(|p| p.field_submit),
            cp(|p| p.accessibility_hidden), cp(|p| p.status_announcements), cp(|p| p.authored_inert),
            cp(|p| p.prompt_fields), cp(|p| p.field_change), cp(|p| p.field_keys), cp(|p| p.hover),
        ].iter().enumerate().map(|(i, &b)| (b as u32) << i).sum();
        let mut answers: Vec<u32> = Vec::new();
        let mut pushed: Vec<Vec<PathBuf>> = Vec::new();
        let mut failure: Option<String> = None;
        let (mut owner_found, mut dialogs_found, mut refusal_found) = (None, None, None);
        let mut events_found = images::ImageEvents::default();
        let mut host_word = 0u32;
        let mut requests = vec![0u32; 256];
        let mut word = [0u64; 1];
        let mut script = Vec::new();
        let packed = loop {
            let packed = k::at_products_features(context, app.as_bytes(), &answers, &mut requests, &mut script, &mut word).unwrap();
            if packed < 0 {
                script.resize(usize::try_from(-packed).unwrap(), 0);
                continue;
            }
            let packed = packed as u64;
            if packed >> 32 & 255 != 1 {
                break packed;
            }
            let at = (packed >> 40) as usize - 1;
            assert_eq!(at, answers.len());
            let (id, args) = (requests[2 * at], requests[2 * at + 1]);
            let arg = |i: u32| args >> i & 1 != 0;
            let mut sources = Vec::new();
            let answer = match id {
                1 => crate::selection::sdui(&plan) as u32,
                2 => match fs::write(bundle.join("vectors.bin"), vector_data.take().unwrap()) {
                    Ok(()) => 0,
                    Err(e) => { failure = Some(e.to_string()); 1 << 31 }
                },
                3 => crate::selection::native(&plan, "Image") as u32,
                4 => match swift_link::select_opt_in_hosts(&plan, app_dir, arg(0), arg(1), arg(2), &mut sources, &mut own) {
                    Ok(h) => {
                        let a = [h.video, h.native_views, h.select_control, h.slider, h.switch_control,
                            h.date_picker, h.material, h.box_shadow, h.uses_transform, h.transform,
                            h.scroll_edge, h.refresh, h.motion, h.native_tab_bar, h.custom_fonts]
                            .iter().enumerate().map(|(i, &b)| (b as u32) << i).sum();
                        hosts = h;
                        host_word = a;
                        a
                    }
                    Err(e) => { failure = Some(e.to_string()); 1 << 31 }
                },
                5 => crate::selection::image_control_hit(&plan) as u32,
                6 => { events_found = images::ImageEvents::select(&plan, arg(0), arg(1)); events_found.any() as u32 }
                7 => crate::selection::accessibility(&plan) as u32,
                8 => crate::selection::test_identifiers(&plan) as u32,
                9 => crate::selection::visual_effects(&plan) as u32,
                10 => crate::selection::snap(&plan) as u32,
                11 => crate::selection::native(&plan, "Head") as u32,
                12 => crate::selection::landmarks(&plan) as u32,
                13 => crate::selection::colour_scopes(&plan) as u32,
                14 => exact_core_link::plan_uses_set_scheme(&plan) as u32,
                15 => crate::selection::hrefs(&plan) as u32,
                16 => {
                    let o = swift_hooks::owner_policy(&plan);
                    let a = o.enabled as u32 | (o.routed as u32) << 1 | (o.element_scroll as u32) << 2;
                    owner_found = Some(o);
                    a
                }
                17 => crate::selection::fold_env(&plan) as u32,
                18 => crate::selection::viewport(&plan) as u32,
                19 => crate::selection::header_search(&plan) as u32,
                20 => !crate::admit::bar_menu_nodes(&plan).is_empty() as u32,
                21 => crate::selection::navigation_chrome(&plan) as u32,
                22 => crate::selection::viewport_preferences(&plan) as u32,
                23 => match fold_sdk_source(&sdk) {
                    Ok(path) => { sources.push(path); 0 }
                    Err(e) => { failure = Some(e.to_string()); 1 << 31 }
                },
                24 => {
                    let d = captured_inputs::DialogEntries::for_plan(&plan, arg(0), arg(1), arg(2));
                    let a = d.as_ref().map_or(0, |d| 1 | (d.commands as u32) << 1 | (d.guards as u32) << 2);
                    dialogs_found = Some(d);
                    a
                }
                25 => crate::selection::alerts(&plan) as u32,
                26 => {
                    let r = sharing::command_refusal(&plan, arg(0), arg(1));
                    let a = r.is_some() as u32;
                    refusal_found = r;
                    a
                }
                27 => sharing::uses_share(&plan) as u32,
                28 => sharing::uses_open_url(&plan) as u32,
                29 => exact_core_link::plan_uses_field_commands(&plan) as u32,
                30 => crate::selection::native(&plan, "Field") as u32,
                31 => crate::selection::field_insets(&plan) as u32,
                32 => crate::selection::textarea(&plan) as u32,
                33 => crate::selection::growing_textarea(&plan) as u32,
                34 => crate::selection::field_policy(&plan) as u32,
                35 => crate::selection::field_submit(&plan) as u32,
                36 => crate::selection::accessibility_hidden(&plan) as u32,
                37 => crate::selection::status_announcements(&plan) as u32,
                38 => prebuilt::authored_inert(&plan) as u32,
                39 => crate::selection::prompt_fields(&plan) as u32,
                40 => crate::selection::field_handles(&plan, exact_plan::EventKind::Change) as u32,
                41 => crate::selection::field_handles(&plan, exact_plan::EventKind::Key) as u32,
                42 => plan.handlers.iter().any(|handler| handler.event == exact_plan::EventKind::Hover) as u32,
                43 => crate::selection::field_handles(&plan, exact_plan::EventKind::Input) as u32,
                44 => swift_hooks::needs_gesture_bridge(&plan) as u32,
                45 => exact_core_plan::presentation::hears_pan(&plan) as u32,
                46 => swift_hooks::plan_uses_gesture_commits(&plan) as u32,
                47 => crate::selection::separator_keys(&plan) as u32,
                48 => crate::selection::native_hints(&plan) as u32,
                49 => crate::selection::inline_paragraphs(&plan) as u32,
                50 => crate::selection::typography(&plan) as u32,
                _ => unreachable!("lattice request {id}"),
            };
            pushed.push(sources);
            answers.push(answer);
        };
        match packed >> 32 & 255 {
            0 => {}
            2 => return Err(failure.take().unwrap().into()),
            3 => return Err(refusal_found.unwrap().1.into()),
            _ => unreachable!(),
        }
        let script = &script[..(packed & 0xffff_ffff) as usize];
        for line in script.split(|&b| b == b'\n').filter(|line| !line.is_empty()) {
            let text = std::str::from_utf8(line).unwrap();
            let bits = |rest: &str| rest.parse::<u32>().unwrap();
            if let Some(n) = text.strip_prefix("@q") {
                sources.extend(pushed[bits(n) as usize].drain(..));
            } else if let Some(b) = text.strip_prefix("@e") {
                let b = bits(b);
                captured_inputs::add_editor_sources(&mut sources, b & 1 != 0, b & 2 != 0, b & 4 != 0);
            } else if let Some(b) = text.strip_prefix("@v") {
                let b = bits(b);
                captured_inputs::add_event_sources(&mut sources, &plan, b & 1 != 0, b & 2 != 0, b & 4 != 0);
            } else {
                sources.push(root().join(text));
            }
        }
        let f = |i: u32| word[0] >> i & 1 != 0;
        assert!(f(56) && f(57) && f(58));
        let swift_link::OptInHosts {
            video,
            native_views,
            select_control,
            date_picker,
            slider,
            switch_control,
            material,
            box_shadow,
            transform,
            refresh,
            scroll_edge,
            native_tab_bar,
            custom_fonts,
            uses_transform,
            motion,
            ..
        } = hosts;
        own.date_picker = date_picker;
        image_events = events_found;
        vectors = f(0);
        sdui = f(1);
        images = f(2);
        image_control_hit = f(3);
        let reloadable = f(4);
        accessibility = f(5);
        test_identifiers = f(6);
        visual_effects = f(7);
        snap = f(8);
        document_head = f(9);
        landmarks = f(10);
        colour_scopes = f(11);
        let scheme = f(12);
        scene_admission = f(13);
        hrefs = f(14);
        let mut owner = owner_found.unwrap();
        owner.element_scroll = f(15);
        let fold_env = f(16);
        viewport = f(17);
        let search = f(18);
        let bar_menus = f(19);
        own.bar_menus = bar_menus;
        nav_chrome = f(20);
        companion = f(21);
        dialog_commands = f(22);
        back_guards = f(23);
        alerts = f(24);
        let share = f(26);
        let open_url = f(27);
        let field_commands = f(28);
        field = f(29);
        keyboard_host = f(30);
        let padded_fields = f(31);
        let textarea = f(32);
        let growing_textarea = f(33);
        field_policy = f(34);
        let resident_submit = f(35);
        let field_submit = f(36);
        accessibility_hidden = f(37);
        status_announcements = f(38);
        authored_inert = f(39);
        prompt_fields = f(40);
        field_change = f(41);
        field_keys = f(42);
        hover = f(43);
        field_input = f(44);
        gestures = f(45);
        own.set_gestures(gestures);
        let layout_pan = f(46);
        let gesture_commits = f(47);
        let keys = f(49);
        native_hints = f(51);
        let paragraphs = f(52);
        typography = f(53);
        let every_row = f(54);
        let dialogs = dialogs_found.unwrap();
        assert_eq!(dialogs.is_some(), f(55));
        let _ = (f(25), f(48), f(50), custom_fonts);
