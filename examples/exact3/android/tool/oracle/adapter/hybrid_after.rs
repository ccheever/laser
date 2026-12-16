    // After the walk K decides every check (at_hybrid_after). The host runs
    // the tools and the decoders other crates own when K asks, and passes
    // their facts in a and b: lists are u32 LE lengths, each before its bytes.
    fn list<'a>(items: impl IntoIterator<Item = &'a [u8]>) -> Vec<u8> {
        let mut out = Vec::new();
        for item in items {
            out.extend_from_slice(&(item.len() as u32).to_le_bytes());
            out.extend_from_slice(item);
        }
        out
    }
    let mut dex_classes = HashSet::new();
    let mut classes = Vec::new();
    let mut exports = String::new();
    let mut dynsym = String::new();
    let symbols = unstripped_android_symbols.clone().unwrap_or_default();
    let wdebug = world.map(|w| format!("{w:?}")).unwrap_or_default();
    let mut bits = 0u32;
    if options.expect_dynamic_colours {
        bits |= 1;
    }
    if let Some(v) = options.expect_native_views {
        bits |= if v { 6 } else { 2 };
    }
    if unstripped_android_symbols.is_some() {
        bits |= 8;
    }
    if options.app_dir.is_some() {
        bits |= 16;
    }
    if expected.allow_cleartext {
        bits |= 32;
    }
    let mut tree = String::new();
    let mut decoded_plan = None;
    let mut extensions = Vec::new();
    let mut routes = std::collections::BTreeMap::new();
    let (mut a, mut b) = (Vec::new(), Vec::new());
    loop {
        let status = crate::ffi::at_hybrid_after(
            payload,
            &rows,
            world.unwrap_or("").as_bytes(),
            world.is_some(),
            bits,
            &classes,
            exports.as_bytes(),
            dynsym.as_bytes(),
            symbols.as_bytes(),
            wdebug.as_bytes(),
            &a,
            &b,
            &mut state,
            &mut text,
        )
        .unwrap();
        match status {
            0 => break,
            1 => return Err(said(&text, &state)),
            2 => {}
            _ => panic!("at_hybrid_after refused the adapter's buffers"),
        }
        a.clear();
        b.clear();
        match state[21] {
            5 => {
                for &(_, dex) in &dex_entries {
                    game::collect_dex_classes(dex, &mut dex_classes)?;
                }
                crate::native_views::check_release_class(&dex_classes, modules, resource_inventory)?;
                exports = tools.exported(HYBRID_LIB, android_lib.unwrap())?;
                if let Some(vb) = vectors_bytes {
                    validate_vectors_bin(vb)?;
                }
                let plan = exact_plan::Plan::decode(plan_bytes.unwrap())
                    .map_err(|e| format!("{HYBRID_PLAN} decode failed: {e}"))?;
                classes = list(dex_classes.iter().map(|c| c.as_bytes()));
                a = crate::at_node_kinds(&plan);
                b.push(exact_core_plan::has_app_sources(&plan) as u8);
                decoded_plan = Some(plan);
            }
            6 => {
                let plan = decoded_plan.as_ref().unwrap();
                extensions = list(plan.package_extensions().into_values().map(str::as_bytes));
                a = extensions.clone();
                b = list(plan.modules.iter().map(|row| plan.str(row.package).as_bytes()));
            }
            7 => {
                use exact_module_schema::{local, Target};
                let release: local::Release = serde_json::from_slice(modules.unwrap())
                    .map_err(|e| format!("{MODULES}: {e}"))?;
                a = extensions.clone();
                b.push((release.target == Target::Android) as u8);
                b.extend_from_slice(&(release.surface.entries.len() as u32).to_le_bytes());
                for entry in &release.surface.entries {
                    b.push(!entry.view_commands.is_empty() as u8);
                    b.extend(list([entry.symbol_kind.as_bytes()]));
                }
                b.extend(list(release.implementations.keys().map(String::as_bytes)));
                routes = release.protocol_routes;
            }
            8 => routes = exact_module_schema::local::protocol_routes(options.app_dir.as_deref().unwrap())?,
            9 => {
                let current = exact_module_schema::local::release(
                    options.app_dir.as_deref().unwrap(),
                    decoded_plan.as_ref().unwrap(),
                    exact_module_schema::Target::Android,
                )?;
                b.push(current.is_some() as u8);
                a = current.unwrap_or_default();
            }
            10 => crate::native_views::protocol::validate(decoded_plan.as_ref().unwrap(), &routes)?,
            11 => {
                a = exact_vector::bake(decoded_plan.as_ref().unwrap())
                    .map_err(|e| format!("bake vectors check failed: {e}"))?
            }
            12 => exact_js_ibex::IbexAppCarrier::verify_plan_exports(decoded_plan.as_ref().unwrap(), ibc_bytes.unwrap())
                .map_err(|e| format!("{HYBRID_IBC} export parity failed: {e}"))?,
            13 => {
                let manifest = exact_loader::exls::decode(launch_exls_bytes.unwrap(), plan_bytes, expected.allow_cleartext)
                    .map_err(|e| format!("{HYBRID_LAUNCH_EXLS} validation failed: {e}"))?;
                a.push(manifest.pre_url_rows.is_empty() as u8);
                a.push(manifest.has_route_dependent() as u8);
            }
            14 => a = tools.needed(HYBRID_LIB, android_lib.unwrap())?.into_bytes(),
            15 => dynsym = tools.dynamic_symbols(HYBRID_LIB, android_lib.unwrap())?,
            16 => a = tools.needed(SURFACE_LIB, surface_lib.unwrap())?.into_bytes(),
            17 => {
                let actual = std::str::from_utf8(&payload[state[22] as usize..][..state[23] as usize]).unwrap();
                a = format!("{actual:?}").into_bytes();
            }
            18 => {
                let (shader_name, shader_bytes) = shader_entry.unwrap();
                game::shader_bundle(shader_name, shader_bytes)?;
                if let Some((asset_name, asset_bytes)) = asset_entry {
                    game::asset_bundle(asset_name, asset_bytes)?;
                }
                tools.verify_shader_bundle_with_assets(world.unwrap(), shader_name, shader_bytes, asset_entry)?;
            }
            19 => {
                let badge;
                (badge, tree) = tools.inspect()?;
                launchable(&badge, &expected.package, expected.min_sdk, TARGET_SDK, HYBRID_ACTIVITY)?;
                native_extraction(&tree)?;
                // verify::attribute is K (at_attribute); K decides check_cleartext.
                let values = verify::attribute(&tree, "      E: application ", "usesCleartextTraffic(0x010104ec)");
                b.push(values.is_some() as u8);
                if let Some(values) = values {
                    a = list(values.iter().map(|v| v.as_bytes()));
                    b.extend_from_slice(format!("{values:?}").as_bytes());
                }
            }
            22 => crate::native_views::protocol::verify(&tree, HYBRID_ACTIVITY, std::mem::take(&mut routes))?,
            _ => panic!("at_hybrid_after asked for an unknown host step"),
        }
    }
