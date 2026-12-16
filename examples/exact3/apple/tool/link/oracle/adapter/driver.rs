pub(super) fn compile_and_link(
    ctx: &SwiftLinkInputs<'_>,
    mut sources: Vec<PathBuf>,
    mut action: BuildAction<'_>,
) -> Result<Option<Product>> {
    let Options {
        simulator,
        development,
        reference,
    } = ctx.options;
    let target = catalogue::target(simulator);
    let mut staged: Option<crate::order_file::StagedOrderFile> = None;
    let mut bridge = String::new();
    let mut args: Vec<String> = vec![];
    let mut link: Vec<String> = vec![];
    let mut separate = false;
    let mut catalogue = String::new();
    let mut archive = PathBuf::new();
    let mut symbols = String::new();
    let mut binary = Vec::new();
    let mut plist = String::new();
    let package = native_views::local::Build {
        out: ctx.out,
        cache: ctx.swift_cache_root,
        resources: ctx.bundle,
        sdk: ctx.sdk,
        sdk_name: ctx.sdk_name,
        triple: ctx.triple,
        clipboard: ctx.clipboard_writer,
    };
    let mut job = [0u32; 4];
    loop {
        let stage = job[0];
        let transport = if stage == 1 {
            source_rows(&sources, 0).2
        } else {
            0
        };
        let facts = include!(concat!(env!("LINK_LIB"), "/facts.rs"));
        let piece = String::from_utf8(paths::bytes(|d| k::at_link_piece(&facts, d))).unwrap();
        let probe = ctx.probe.map_or("", |p| p.name);
        let commands = paths::bytes(|d| {
            k::at_swift_link(stage, &facts, ctx.app.as_bytes(), probe.as_bytes(), d)
        });
        let mut slots = vec![0u64; commands.len()];
        let values = paths::bytes(|dst| {
            k::at_link_arguments(
                &commands,
                root().to_string_lossy().as_bytes(),
                ctx.out.to_string_lossy().as_bytes(),
                ctx.sdk_name.as_bytes(),
                ctx.sdk.as_bytes(),
                ctx.triple.as_bytes(),
                &mut slots,
                dst,
            )
        });
        loop {
            assert!(k::at_link_request(&mut job, &commands).unwrap());
            let end = job[2];
            let op = std::str::from_utf8(&commands[job[1] as usize..end as usize - 1]).unwrap();
            let response = (|| -> Result<Option<Product>> {
                let start = job[1] as usize;
                let offsets = slots[start + 1];
                let data = &values[(offsets >> 32) as usize..offsets as u32 as usize];
                match slots[start] {
                    1 => args.push(std::str::from_utf8(data).unwrap().to_owned()),
                    2 => link.push(std::str::from_utf8(data).unwrap().to_owned()),
                    3 => bridge.push_str(std::str::from_utf8(data).unwrap()),
                    4 => paths::link_paths(&mut args),
                    5 => paths::link_paths(&mut link),
                    0 => (),
                    _ => unreachable!(),
                }
                if slots[start] != 0 {
                    return Ok(None);
                }
                let (tag, value) = op.split_once(':').unwrap_or((op, ""));
                match tag {
                    "@calls" => bridge.push_str(native_views::calls::HEADER),
                    "@worker" => bridge.push_str(native_views::calls::WORKER),
                    "@remove_ibex" => {
                        sources = source_rows(&sources, 3)
                            .0
                            .into_iter()
                            .map(|i| sources[i].clone())
                            .collect();
                    }
                    "@source" => sources.push(root().join(value)),
                    "@canvas_header" => bridge.push_str(&canvas::header()),
                    "@world_attach" => world::attach(
                        &root(),
                        ctx.app_worlds,
                        ctx.selected_inputs.is_some(),
                        ctx.two_contacts,
                        &mut bridge,
                        &mut sources,
                    ),
                    "@sdui_attach" => sdui::attach(&root(), ctx.sdui, &mut bridge, &mut sources),
                    "@write" => {
                        fs::write(ctx.out.join(value), &bridge).map_err(|e| e.to_string())?
                    }
                    "@source_paths" => source_paths(&mut args, ctx.out, ctx.sdk),
                    "@separate" => separate = true,
                    "@compile_args" => (),
                    "@clipboard" => super::clipboard::attach(
                        ctx.out,
                        ctx.sdk,
                        ctx.triple,
                        ctx.swift_cache_root,
                        &mut args,
                        separate.then_some(&mut link),
                    )?,
                    "@attach" => {
                        if separate {
                            link.extend(
                                ctx.own
                                    .packages
                                    .attach_development(&package, &mut sources)?,
                            );
                        } else {
                            args.extend(ctx.own.packages.attach(&package, &mut sources)?);
                        }
                    }
                    "@ordinary" => args.extend(
                        prebuilt::Recipe::new(ctx.resident.unwrap().2).ordinary_swift_flags(),
                    ),
                    "@canvas_inputs" => {
                        args.extend(ctx.canvas_product.unwrap().swift_input_flags())
                    }
                    "@draws" => args.extend(
                        ctx.canvas_product
                            .expect("resident Canvas product")
                            .resident_swift_defines(ctx.resident.unwrap().2),
                    ),
                    "@vectors" => {
                        let file = vectors::swift(
                            ctx.out,
                            ctx.sdk,
                            ctx.triple,
                            development,
                            ctx.swift_cache_root,
                            separate.then_some(&mut args),
                        )?;
                        if !ctx.compile_only {
                            (if separate { &mut link } else { &mut args })
                                .push(file.display().to_string());
                        }
                    }
                    "@mark" => ctx.own.mark(&mut sources),
                    "@clock" => prebuilt::compile_clock_object(
                        ctx.sdk_name,
                        ctx.triple,
                        ctx.sdk,
                        ctx.out,
                        ctx.compile_only,
                        separate,
                        if separate { &mut link } else { &mut args },
                    )?,
                    "@status" => prebuilt::status_observation(
                        simulator,
                        ctx.app,
                        ctx.app_dir,
                        &mut sources,
                        &mut args,
                    ),
                    "@seed" => {
                        seed_patches::stage_development_sources(development, &mut sources, ctx.out)?
                    }
                    "@host" => {
                        let (ids, n, _) = source_rows(&sources, 2);
                        let swift: Vec<_> = ids[..n].iter().map(|&i| sources[i].clone()).collect();
                        let object = native_views::reuse::host_object(ctx.out, &args, &swift)?;
                        link.push(object.display().to_string());
                        link.extend(ids[n..].iter().map(|&i| sources[i].display().to_string()));
                        args = std::mem::take(&mut link);
                    }
                    "@without_archives" | "@all_sources" => {
                        let (ids, _, _) =
                            source_rows(&sources, u32::from(tag == "@without_archives"));
                        args.extend(ids.iter().map(|&i| sources[i].display().to_string()));
                    }
                    "@check_clock" => {
                        captured_inputs::check_clock(ctx.clock, ctx.selected_inputs, &piece, &args)?
                    }
                    "@compile" => {
                        run_swift(&args, ctx.swift_cache_root)?;
                        return Ok(None);
                    }
                    "@canvas_archive" => {
                        args.push(ctx.canvas_product.unwrap().archive.display().to_string())
                    }
                    "@fail" => return Err(value.to_owned().into()),
                    "@resident_archive" => {
                        let BuildAction::RecordSwift {
                            archive: Some(path),
                            ..
                        } = &action
                        else {
                            unreachable!()
                        };
                        args.push(path.display().to_string());
                    }
                    "@catalogue" => {
                        catalogue = swift_hooks::scene_catalogue(
                            ctx.vectors,
                            ctx.scene_admission,
                            ctx.native_hints,
                            ctx.typography,
                            ctx.images,
                        )
                    }
                    "@optional" => {
                        archive = swift_hooks::optional_feature_session_archive(
                            target,
                            &catalogue,
                            &piece,
                            ctx.gestures,
                            ctx.ibex_carrier,
                        )?
                    }
                    "@origin_archive" => {
                        archive = origin_product::product_archive(
                            ctx.out,
                            target,
                            &catalogue,
                            &piece,
                            (ctx.probe.is_some(), ctx.origin.unwrap(), ctx.clock),
                        )?
                    }
                    "@origin_link" => origin_product::link(
                        &mut args,
                        (ctx.bundle, ctx.identifier, simulator),
                        ctx.origin.unwrap(),
                    )?,
                    "@own" | "@own_extra" => {
                        archive = ctx.own.archive(
                            ctx.out,
                            ctx.options,
                            ctx.archive_root,
                            (&catalogue, target, &piece),
                            tag == "@own_extra",
                        )?
                    }
                    "@require_archive" => {
                        if !archive.is_file() {
                            let msg = paths::bytes(|d| {
                                k::at_link_missing(target.as_bytes(), ctx.platform.as_bytes(), d)
                            });
                            return Err(Failure::environment(String::from_utf8(msg).unwrap()));
                        }
                        args.push(archive.display().to_string());
                    }
                    "@unused" => {
                        args.push(
                            transport::archive(ctx.out, ctx.sdk, ctx.triple, development)?
                                .display()
                                .to_string(),
                        );
                        args.push(archive.with_file_name(value).display().to_string());
                    }
                    "@frameworks" => ctx.own.link_frameworks(ctx.canvas, !reference, &mut args),
                    "@delivery" => {
                        delivery::link(&mut args, ctx.delivery_json.is_some(), simulator)?
                    }
                    "@account" => {
                        account_origin::link(&mut args, ctx.auth.is_some(), ctx.origin, simulator)?
                    }
                    "@entitle" => entitle_simulator_native_views(
                        &mut args,
                        ctx.bundle,
                        ctx.identifier,
                        simulator,
                        ctx.native_views,
                        ctx.origin.is_some_and(|o| o.account.is_some()),
                    )?,
                    "@world" => world::link_if_selected(
                        &root(),
                        ctx.app_dir,
                        ctx.app_worlds,
                        simulator,
                        ctx.out,
                        &mut args,
                    )?,
                    "@sdui" => {
                        sdui::link_if_selected(&root(), ctx.sdui, simulator, ctx.out, &mut args)?
                    }
                    "@tail" => {
                        staged =
                            crate::order_file::append_link_tail(ctx.out, ctx.executable, &mut args)?
                    }
                    "@edit" =>
                    {
                        #[cfg(test)]
                        if let BuildAction::OriginLinkSeed { edit, .. } = &action {
                            edit(&mut args)?;
                        }
                    }
                    "@run" => {
                        run_swift(&args, ctx.out)?;
                    }
                    "@verify_order" => staged
                        .as_ref()
                        .unwrap()
                        .verify_link_map(&ctx.out.join(value))?,
                    "@record" => {
                        if let BuildAction::RecordSwift { selection, .. } = &mut action {
                            **selection = prebuilt::swift_flag_selection(&args);
                        }
                    }
                    "@nm" => {
                        symbols = run(
                            "xcrun",
                            &["nm".into(), ctx.executable.display().to_string()],
                        )?
                    }
                    "@save" => {
                        fs::write(ctx.out.join(value), &symbols).map_err(|e| e.to_string())?
                    }
                    "@read" => binary = fs::read(ctx.executable).map_err(|e| e.to_string())?,
                    "@verify" => verify_symbols(ctx, &symbols)?,
                    "@markers" => {
                        let prefix = ctx.selected_inputs.map_or("", |v| v.prefix());
                        let mut admits = [0];
                        let sites = String::from_utf8(paths::bytes(|d| {
                            k::at_link_markers(
                                ctx.selected_inputs.is_some(),
                                reference,
                                ctx.canvas,
                                !ctx.app_worlds.is_empty(),
                                prefix.as_bytes(),
                                &mut admits,
                                d,
                            )
                        }))
                        .unwrap();
                        publication::verify_executable_markers(
                            &symbols,
                            &binary,
                            publication::MarkerExpectations {
                                flavor: ctx.flavor,
                                platform: ctx.platform,
                                development,
                                reference,
                                resident: ctx.resident.is_some(),
                                launch_marks: ctx.launch_marks,
                                notes_checks: ctx.notes_checks,
                                observed: ctx.observed,
                                own_observed: ctx.own.observed(),
                                admits_canvas: admits[0] != 0,
                                sites_symbol: &sites,
                            },
                        )?;
                    }
                    "@plist" => {
                        let mut opts = publication::plist_options(
                            ctx.identifier,
                            "Hello",
                            ctx.images,
                            !ctx.app_worlds.is_empty(),
                            ctx.multiple_scenes,
                            ctx.app_fonts.to_vec(),
                            ctx.manifest,
                        );
                        opts.minimum_os = ctx.minimum_os.to_owned();
                        let descriptions: Vec<_> = opts
                            .usage_descriptions
                            .iter()
                            .chain(&ctx.own.packages.purposes)
                            .collect();
                        let order = plist_rows(
                            true,
                            opts.usage_descriptions.len(),
                            descriptions.iter().map(|pair| pair.0),
                        );
                        opts.usage_descriptions = order
                            .iter()
                            .map(|&i| {
                                let (k, v) = descriptions[i];
                                (k.clone(), v.clone())
                            })
                            .collect();
                        opts.authentication_schemes =
                            ctx.own.packages.callbacks.iter().cloned().collect();
                        let extra = ctx.own.packages.url_schemes();
                        let urls: Vec<_> = opts.url_schemes.iter().chain(&extra).collect();
                        let order = plist_rows(false, opts.url_schemes.len(), urls.iter().copied());
                        opts.url_schemes = order.iter().map(|&i| urls[i].clone()).collect();
                        plist = ctx
                            .own
                            .named(exact_apple_stamp::plist::render_info_plist(&opts));
                    }
                    "@finalize" => {
                        return Ok(Some(publication::finalize_bundle(
                            ctx.out,
                            ctx.bundle.to_owned(),
                            ctx.executable.to_owned(),
                            ctx.identifier.to_owned(),
                            &plist,
                            simulator,
                        )?))
                    }
                    _ => unreachable!("unknown link instruction {op}"),
                }
                Ok(None)
            })();
            match k::at_link_complete(&mut job, &commands, stage, end, response.is_ok()).unwrap() {
                1 => continue,
                2 => break,
                3 | 4 => return response,
                _ => unreachable!("invalid link completion"),
            }
        }
    }
}

// Convert caller-owned paths and strings to borrowed row data. Only
// indices cross back: the K job owns classification, order and merging.
fn row_data<'a>(rows: impl Iterator<Item = &'a [u8]>) -> (Vec<u32>, Vec<u8>) {
    let mut bytes = Vec::new();
    let lengths = rows
        .map(|s| {
            bytes.extend_from_slice(s);
            u32::try_from(s.len()).unwrap()
        })
        .collect();
    (lengths, bytes)
}

fn source_rows(paths: &[PathBuf], mode: u32) -> (Vec<usize>, usize, u8) {
    let (lengths, data) = row_data(paths.iter().map(|p| p.as_os_str().as_encoded_bytes()));
    let mut ids = vec![0; paths.len()];
    let mut info = [0; 3];
    assert!(k::at_link_sources(mode, &lengths, &data, &mut ids, &mut info).unwrap());
    ids.truncate(info[1] as usize);
    (
        ids.into_iter().map(|i| i as usize).collect(),
        info[0] as usize,
        info[2] as u8,
    )
}

fn plist_rows<'a>(usage: bool, split: usize, keys: impl Iterator<Item = &'a String>) -> Vec<usize> {
    let (lengths, data) = row_data(keys.map(String::as_bytes));
    let mut ids = vec![0; lengths.len()];
    let n = k::at_link_plist(usage, split.try_into().unwrap(), &lengths, &data, &mut ids).unwrap();
    ids.truncate(n.try_into().unwrap());
    ids.into_iter().map(|i| i as usize).collect()
}

fn verify_symbols(ctx: &SwiftLinkInputs<'_>, symbols: &str) -> Result<()> {
    include!(concat!(env!("LINK_LIB"), "/verify.rs"));
    Ok(())
}
