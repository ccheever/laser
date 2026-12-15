pub(super) fn build_archive(
    root: &Path,
    app: &Path,
    w: &Map,
    target: &str,
    out: &Path,
) -> Result<PathBuf> {
    build_archive_with_options(root, app, w, target, out, false, false)
}

// No phase advances here. Handles, byte loans and child results survive
// until K issues its next request, rejects the job or publishes a path.
pub(super) fn build_archive_with_options(
    root: &Path,
    app: &Path,
    w: &Map,
    target: &str,
    out: &Path,
    debug: bool,
    snapshot: bool,
) -> Result<PathBuf> {
    let mut j = [0u64; 17];
    let mut c = [0u64; 8];
    j[0] = 1;
    let mut manifest = PathBuf::new();
    let mut dirs = BTreeMap::new();
    let rows: Vec<_> = w.iter().collect();
    let mut verified = vec![0; w.len()];
    let mut bundles = vec![];
    let mut bake_target = "";
    let mut read = vec![];
    let (mut encoded, mut plain) = (None, None);
    let mut archive = PathBuf::new();
    let isolated = out.join("world-table-isolated.o");
    let json = app.join("app.json");
    let mut tuple = ("", "", "", "");
    let mut version = String::new();
    let mut object = vec![];
    let mut excluded = vec![];
    let mut markers = vec![];
    let mut err = None;
    let mut detail = String::new();
    let mut path = PathBuf::new();
    let mut context = String::new();
    let mut triple = target;
    loop {
        let status = k::at_world_archive(
            &mut j,
            &c,
            target.as_bytes(),
            w.len().try_into().unwrap(),
            cfg!(target_os = "macos"),
            debug,
            snapshot,
            &mut verified,
        )
        .unwrap();
        if status != 0 {
            if let Some(e) = err {
                return Err(e);
            }
            return k::bytes(|d| {
                k::at_world_refusal(
                    c[3] as u32,
                    c[5] == 1,
                    context.as_bytes(),
                    triple.as_bytes(),
                    &k::display(&path),
                    detail.as_bytes(),
                    d,
                )
            })
            .map(|_| unreachable!());
        }
        if j[8] != 0 {
            return Ok(archive);
        }
        c = [0; 8];
        c[..4].copy_from_slice(&j[9..13]);
        let stage = j[12];
        let flags = j[16];
        let i = j[6] as usize;
        let table_dir = manifest.parent().unwrap_or(out).to_owned();
        let dir = table_dir.as_path();
        let mut process = None;
        detail.clear();
        triple = target;
        let child: Result<()> = (|| {
            match stage {
                1 => {
                    (manifest, dirs) = table_crate_with_dirs(root, app, w, out)?;
                }
                2 => bake_target = world_audit::bake_target_name(target)?,
                3 | 4 | 5 | 6 | 7 | 8 | 9 => {
                    let (name, pkg) = rows[i];
                    let base = &dirs[name];
                    triple = bake_target;
                    context.clone_from(pkg);
                    let shader = world_audit::shader_bundle_filename(i);
                    let dest = dir.join(&shader);
                    let asset = world_audit::asset_bundle_filename(i);
                    let adest = dir.join(&asset);
                    match stage {
                        3 => c[4] = world_audit::resolve_renderer_policy(base, pkg)? as u64,
                        4 => c[4] = world_audit::world_requires_assets(base, pkg)? as u64,
                        5 | 7 | 8 => {
                            let game = root.join("game");
                            let cargo = k::bytes(|d| {
                                k::at_world_bake_manifest(
                                    &k::display(base),
                                    &k::display(&game),
                                    base.starts_with(&game),
                                    d,
                                )
                            })?;
                            let meta =
                                dir.join(k::as_text(k::bytes(|d| k::at_world_meta(i as u32, d))?));
                            let opt = if flags & 64 != 0 {
                                k::display(&adest)
                            } else {
                                vec![]
                            };
                            let kind = match stage {
                                5 => 0,
                                7 => 1,
                                _ => 2,
                            };
                            let args = k::bytes(|d| {
                                k::at_world_bake(
                                    kind,
                                    &cargo,
                                    pkg.as_bytes(),
                                    triple.as_bytes(),
                                    &k::display(&dest),
                                    &k::display(&meta),
                                    &opt,
                                    d,
                                )
                            })?;
                            path = dest;
                            match Command::new("cargo")
                                .args(k::strings(&args))
                                .env_remove("CARGO_ENCODED_RUSTFLAGS")
                                .status()
                            {
                                Ok(exit) => c[4] = exit.success() as u64,
                                Err(e) => {
                                    c[5] = 1;
                                    detail = e.to_string();
                                }
                            }
                        }
                        6 | 9 => {
                            path = if stage == 6 { adest } else { dest };
                            match fs::read(&path) {
                                Ok(data) => {
                                    if stage == 6 {
                                        world_audit::verify_asset_bundle_magic(&data, pkg, &path)?;
                                    }
                                    bundles.push(data);
                                }
                                Err(e) => {
                                    c[5] = 1;
                                    detail = e.to_string();
                                }
                            }
                        }
                        _ => unreachable!(),
                    }
                }
                10 => {
                    let pairs = k::frame(w.iter().flat_map(|(name, pkg)| [name, pkg]));
                    let mut buf = vec![0; pairs.len() + 64 * w.len()];
                    let source =
                        k::bytes(|d| k::at_world_assembled(&pairs, &verified, &mut buf, d))?;
                    fs::write(dir.join("lib.rs"), source).map_err(|e| e.to_string())?;
                }
                11 => c[4] = json.is_file() as u64,
                12 => {
                    path = json.clone();
                    match fs::read(&path) {
                        Ok(data) => read = data,
                        Err(e) => {
                            c[5] = 1;
                            detail = e.to_string();
                        }
                    }
                }
                13 => {
                    let names = k::frame(w.keys());
                    let list = k::tape(read.len(), |e, t, d| {
                        k::at_world_app_contacts(&read, &names, &k::display(&json), e, t, d)
                    })?;
                    c[4] = (!list.is_empty()) as u64;
                }
                14 => encoded = std::env::var("CARGO_ENCODED_RUSTFLAGS").ok(),
                15 => plain = std::env::var("RUSTFLAGS").ok(),
                16 => {
                    let cfg = k::strings(&k::bytes(|d| {
                        k::at_world_cargo(
                            &k::display(&manifest),
                            target.as_bytes(),
                            flags & 4 != 0,
                            flags & 8 != 0,
                            flags & 16 != 0,
                            d,
                        )
                    })?);
                    let mut parts = cfg.splitn(2, |s| s.is_empty());
                    let args = parts.next().unwrap();
                    let opts = parts.next().unwrap();
                    let extra: Vec<_> = opts[1..].iter().map(String::as_str).collect();
                    let env = world_audit::merged_encoded_rustflags(
                        encoded.as_deref(),
                        plain.as_deref(),
                        &extra,
                    );
                    process = Some(
                        Command::new("cargo")
                            .args(args)
                            .env("CARGO_TARGET_DIR", out.join(&opts[0]))
                            .env("CARGO_ENCODED_RUSTFLAGS", env)
                            .stderr(std::process::Stdio::inherit())
                            .output(),
                    );
                }
                17 => {
                    let stdout = String::from_utf8_lossy(&read);
                    let data = k::tape(stdout.len(), |e, t, d| {
                        k::at_world_artifact(stdout.as_bytes(), e, t, d)
                    })?;
                    archive = PathBuf::from(k::as_text(data));
                }
                18 | 19 | 21 | 23 => {
                    if stage == 18 {
                        tuple = darwin_platform(target).ok_or_else(|| {
                            k::bytes(|d| {
                                k::at_world_refusal(18, false, b"", target.as_bytes(), b"", b"", d)
                            })
                            .unwrap_err()
                        })?;
                    }
                    let (kind, file) = match stage {
                        18 => (0, archive.clone()),
                        19 => (1, archive.clone()),
                        21 => (2, PathBuf::from(tuple.3)),
                        _ => (3, isolated.clone()),
                    };
                    path = file;
                    let data = k::bytes(|d| k::at_world_inspect(kind, &k::display(&path), d))?;
                    process = Some(Command::new("xcrun").args(k::strings(&data)).output());
                }
                20 => {
                    world_audit::audit_archive_symbols(&String::from_utf8_lossy(&read))?;
                }
                22 => {
                    let args = ld_r_args(&archive, &isolated, tuple.0, tuple.1, tuple.2, &version);
                    process = Some(Command::new("xcrun").args(args).output());
                }
                24 => {
                    let decl = k::as_text(k::bytes(|d| {
                        k::at_world_declared(flags & 8 != 0, flags & 16 != 0, d)
                    })?);
                    let expected = world_audit::expected_world_exports(&decl)?;
                    world_audit::verify_isolated_exports(
                        &String::from_utf8_lossy(&read),
                        &expected,
                    )?;
                }
                25 => {
                    path = isolated.clone();
                    match fs::read(&path) {
                        Ok(data) => {
                            object = data;
                            excluded = world_audit::find_embedded_ranges(&object, &bundles);
                        }
                        Err(e) => {
                            c[5] = 1;
                            detail = e.to_string();
                        }
                    }
                }
                26 => {
                    markers = world_audit::derive_world_dev_markers(
                        &dirs.values().cloned().collect::<Vec<_>>(),
                    )
                }
                27 => {
                    world_audit::audit_object_bytes(
                        &object,
                        &excluded,
                        &markers.iter().map(String::as_str).collect::<Vec<_>>(),
                    )?;
                    archive = isolated.clone();
                }
                _ => unreachable!(),
            }
            Ok(())
        })();
        if let Err(e) = child {
            err = Some(e);
            c[5] = 2;
        }
        if let Some(output) = process {
            match output {
                Ok(v) => {
                    read = v.stdout;
                    detail = String::from_utf8_lossy(&v.stderr).into_owned();
                    c[4] = v.status.success() as u64;
                }
                Err(e) => {
                    detail = e.to_string();
                    c[5] = 1;
                }
            }
            if stage == 21 {
                let raw = String::from_utf8_lossy(&read);
                version = k::as_text(k::bytes(|d| {
                    k::at_world_versions(raw.as_bytes(), tuple.2.as_bytes(), c[4] != 0, d)
                })?);
            }
        }
    }
}
