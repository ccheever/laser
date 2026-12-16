#[test]
fn harvest_emitters() {
    use crate::{emit, frame, json, record};
    for (worlds, canvas, names, surface) in [
        (false, false, vec![], None),
        (false, true, vec![], None),
        (true, false, vec![], Some("arena")),
        (true, true, vec![], None),
        (true, false, vec!["arena"], None),
        (true, true, vec!["arena", "é", ""], Some("é\n\"\t")),
        (true, false, vec![], Some("")),
    ] {
        let contacts: Vec<String> = names.iter().map(|s| s.to_string()).collect();
        for view in [true, false] {
            let mut text = String::new();
            if view {
                emit_view_hooks(
                    &mut text,
                    &swift_hooks::SwiftHooks {
                        worlds,
                        canvas,
                        world_surface: surface.map(str::to_owned),
                        contact_surfaces: contacts.clone(),
                    },
                );
            } else {
                emit_swift_hooks(&mut text, worlds, surface, &contacts);
            }
            emit(
                "hooks",
                json!([
                    view,
                    canvas,
                    worlds,
                    surface.is_some(),
                    surface.unwrap_or_default(),
                    frame(&contacts)
                ]),
                text.into_bytes(),
                false,
            );
        }
    }
    let declared = BTreeMap::from([
        ("arena".into(), "game".into()),
        ("garden".into(), "game".into()),
    ]);
    for names in [
        json!([]),
        json!(["arena"]),
        json!(["unlisted"]),
        json!(["arena", "other"]),
        json!(["arena", false]),
        json!(["arena", "arena"]),
        json!("arena"),
        json!([1]),
        json!(["garden", "arena"]),
        json!([{}]),
        json!(null),
    ] {
        let m = json!({"apple":{"twoFingerWorlds":names}});
        record(
            "contacts",
            json!([m.to_string(), frame(declared.keys())]),
            &contact_surfaces(&m, &declared),
            |v| frame(v),
        );
    }
    record(
        "contacts",
        json!(["{}", frame(declared.keys())]),
        &contact_surfaces(&json!({}), &declared),
        |v| frame(v),
    );
    for selected in [true, false] {
        let empty = BTreeMap::new();
        for captured in [true, false] {
            for two in [true, false] {
                let mut b = String::new();
                let mut paths = vec![];
                attach(
                    Path::new(""),
                    if selected { &declared } else { &empty },
                    captured,
                    two,
                    &mut b,
                    &mut paths,
                );
                let mut fields = vec![];
                if !b.is_empty() {
                    fields.push(b);
                }
                fields.extend(paths.iter().map(|p| p.display().to_string()));
                emit(
                    "attach",
                    json!([selected, captured, two]),
                    frame(fields),
                    false,
                );
            }
        }
    }
    for (name, pkg) in [
        ("a \"b\"", "pkg-x"),
        ("world", "9lives"),
        ("world", "chronobounce"),
        ("world", "exact-game-greybox"),
        ("world", "exact-game-plant-life"),
        ("garden", "exact-game-plant-life"),
        ("world", "overflow-world"),
        ("world", "custom-world"),
        ("😀\u{301}", "_p0"),
        ("", ""),
        ("x", "a.b"),
        ("x", "-abc"),
    ] {
        for mask in 0..4 {
            let w = BTreeMap::from([(name.to_string(), pkg.to_string())]);
            let mut shader = BTreeMap::new();
            let mut asset = BTreeMap::new();
            let mut fields = vec![name.as_bytes().to_vec(), pkg.as_bytes().to_vec()];
            for (i, map, suffix) in [(1, &mut shader, "shaders"), (2, &mut asset, "assets")] {
                if mask & i != 0 {
                    let file = format!("world-0.{suffix}");
                    map.insert(name.to_owned(), file.clone());
                    fields.push([&[1u8][..], file.as_bytes()].concat());
                } else {
                    fields.push(vec![0]);
                }
            }
            if mask != 2 {
                record(
                    "assembled",
                    json!([frame([name, pkg]), [mask]]),
                    &table_source_with_shaders(&w, &shader, &asset),
                    |v| v.as_bytes().to_vec(),
                );
            }
            record(
                "source",
                json!([frame(fields)]),
                &table_source_with_shaders(&w, &shader, &asset),
                |v| v.as_bytes().to_vec(),
            );
        }
    }
    for name in [
        "aarch64-apple-ios",
        "aarch64-apple-ios-sim",
        "aarch64-apple-darwin",
        "x86_64-apple-darwin",
        "bad",
    ] {
        let answer =
            darwin_platform(name).map_or_else(Vec::new, |(a, b, c, d)| frame([a, b, c, d]));
        emit("platform", json!([name]), answer, false);
    }
    let args = ld_r_args(
        Path::new("/tmp/libw.a"),
        Path::new("/tmp/world.o"),
        "arm64",
        "ios-simulator",
        "16.0",
        "18.0",
    );
    emit(
        "ld",
        json!([
            "/tmp/libw.a",
            "/tmp/world.o",
            "arm64",
            "ios-simulator",
            "16.0",
            "18.0"
        ]),
        frame(args),
        false,
    );
}
#[test]
fn harvest_tables() {
    use crate::{emit, frame, json, record};
    for (doc,pkg) in [
        ("[package]\nname='custom-world'","custom-world"),
        ("[dependencies]\npkg={path='../one'}\n[patch.crates-io]\nother={path='../data', version='0.1.0'}","pkg"),
        ("[dependencies]\npkg={path='/fixed'}","pkg"),
        ("[dependencies]\npkg={path='.'}","exact-apple-world"),
        ("",TABLE_PACKAGE),("","not-listed")
    ]{
        let tmp=tempfile::tempdir().unwrap();
        let root=tmp.path();
        let app=root.join("app");
        fs::create_dir(&app).unwrap();
        fs::write(app.join("Cargo.toml"),doc).unwrap();
        let worlds=BTreeMap::from([("world".to_owned(),pkg.to_owned())]);
        let result=table_crate_with_dirs(root,&app,&worlds,root);
        let stable=|s:&str|s.replace(root.to_str().unwrap(),"/base");
        if let Ok((path,dirs))=&result{
            let dir=stable(dirs["world"].to_str().unwrap());
            emit("resolve",json!([doc,"/base/app","/base/app","world",pkg,0]),[&[0][..],dir.as_bytes()].concat(),false);
            let args=json!([doc,"/base/app","/base/apple/world",frame([pkg,&dir])]);
            emit("table",args,stable(&fs::read_to_string(path).unwrap()).into_bytes(),false);
        }else{
            let stage=if pkg=="not-listed"{3}else{0};
            emit("resolve",json!([doc,"/base/app","/base/app","world",pkg,stage]),stable(&result.unwrap_err().to_string()).into_bytes(),true);
        }
    }
    for (i, s) in [
        header(),
        session_bridge_header(),
        contact_header(),
        include_str!("../../../world/include/exact_world_snapshot.h"),
    ]
    .iter()
    .enumerate()
    {
        emit("header", json!([i]), s.as_bytes().to_vec(), false);
    }
}

#[test]
fn harvest_commands() {
    use crate::{emit, frame, json};
    let root = Path::new("fixture");
    let app = Path::new("fixture/app");
    let out = Path::new("fixture/out");
    fs::create_dir_all(app.join("examples")).unwrap();
    fs::write(app.join("examples/bake_shaders.rs"), "").unwrap();
    fs::write(
        app.join("app.json"),
        r#"{"apple":{"twoFingerWorlds":["world"]}}"#,
    )
    .unwrap();
    let worlds = BTreeMap::from([("world".into(), "pkg".into())]);
    let good="garbage\n{}\n{\"reason\":\"compiler-artifact\",\"target\":{\"name\":\"exact_apple_world_table\"},\"filenames\":[null,\".a\",\"a.b\",\"first.a\",\"last.a\"]}\n";
    let manifest = "fixture/out/world-table/Cargo.toml";
    let target = "aarch64-apple-ios-sim";
    let shader = "fixture/out/world-table/world-0.shaders";
    let meta = "fixture/out/world-table/world-0.meta.json";
    let asset = "fixture/out/world-table/world-0.assets";
    for (debug, snapshot, needs, mode) in [
        (true, true, true, ""),
        (true, false, false, "llvm-nm"),
        (false, false, false, ""),
        (false, true, false, "bad-output"),
    ] {
        fs::write(app.join("Cargo.toml"),format!("[package]\nname='pkg'\n[package.metadata.exact.world]\nrenderer='baked'\nassets={needs}\n")).unwrap();
        let mut header_bytes = header().to_owned();
        if snapshot {
            header_bytes.push_str(include_str!(
                "../../../world/include/exact_world_snapshot.h"
            ));
        }
        header_bytes.push_str(contact_header());
        let exports = world_audit::expected_world_exports(&header_bytes).unwrap();
        fs::write(
            "exports",
            exports.into_iter().collect::<Vec<_>>().join("\n"),
        )
        .unwrap();
        let stdout = if mode == "bad-output" { "{}\n" } else { good };
        fs::write("mode", mode).unwrap();
        fs::write("stdout", stdout).unwrap();
        fs::write("trace", "").unwrap();
        let result = build_archive_with_options(root, app, &worlds, target, out, debug, snapshot);
        if mode == "bad-output" {
            emit(
                "artifact",
                json!([stdout]),
                result.unwrap_err().to_string().into_bytes(),
                true,
            );
        } else {
            let path = result.unwrap();
            let trace = fs::read_to_string("trace").unwrap();
            let archive = trace
                .lines()
                .find(|l| l.starts_with("llvm-nm"))
                .map(|l| l.split('\0').last().unwrap())
                .unwrap_or(path.to_str().unwrap());
            emit(
                "artifact",
                json!([stdout]),
                archive.as_bytes().to_vec(),
                false,
            );
            emit(
                "declared",
                json!([snapshot, true]),
                header_bytes.into_bytes(),
                false,
            );
        }
        let trace = fs::read_to_string("trace").unwrap();
        for line in trace.lines() {
            let mut args: Vec<_> = line.split('\0').map(str::to_owned).collect();
            match args[0].as_str() {
                "run" => {
                    let kind = match args[9].as_str() {
                        "--bake-assets" => 0,
                        "--contract" => 1,
                        "--verify" => 2,
                        _ => unreachable!(),
                    };
                    emit(
                        "bake_manifest",
                        json!(["fixture/app", "fixture/game", false]),
                        args[3].as_bytes().to_vec(),
                        false,
                    );
                    emit(
                        "bake",
                        json!([
                            kind,
                            "fixture/app/Cargo.toml",
                            "pkg",
                            "ios-sim",
                            shader,
                            meta,
                            if needs { asset } else { "" }
                        ]),
                        frame(args),
                        false,
                    );
                }
                "build" => {
                    args.push(String::new());
                    args.push(
                        PathBuf::from(fs::read_to_string("subdir").unwrap())
                            .file_name()
                            .unwrap()
                            .to_str()
                            .unwrap()
                            .into(),
                    );
                    args.extend(
                        fs::read_to_string("flags")
                            .unwrap()
                            .split('\x1f')
                            .map(str::to_owned),
                    );
                    emit(
                        "cargo",
                        json!([manifest, target, debug, snapshot, true]),
                        frame(args),
                        false,
                    );
                }
                "ld" => emit(
                    "versions",
                    json!(["  27.2  \n", "16.0", true]),
                    args[7].as_bytes().to_vec(),
                    false,
                ),
                _ => {
                    let kind = match args[0].as_str() {
                        "llvm-nm" => 0,
                        "nm" if args[1] == "-U" => 1,
                        "--sdk" => 2,
                        "nm" => 3,
                        _ => unreachable!(),
                    };
                    let path = if kind == 2 {
                        &args[1]
                    } else {
                        args.last().unwrap()
                    };
                    emit("inspect", json!([kind, path]), frame(&args), false);
                }
            }
        }
    }
    fs::write("stdout", good).unwrap();
    fs::write("mode", "").unwrap();
    let exports =
        world_audit::expected_world_exports(&format!("{}{}", header(), contact_header())).unwrap();
    fs::write(
        "exports",
        exports.into_iter().collect::<Vec<_>>().join("\n"),
    )
    .unwrap();
    fs::write(
        app.join("Cargo.toml"),
        "[package]\nname='pkg'\n[package.metadata.exact.world]\nrenderer='baked'\nassets=true\n",
    )
    .unwrap();
    for (stage, mode, path) in [
        (5, "--bake-assets", asset),
        (6, "no-assets", asset),
        (7, "--contract", shader),
        (8, "--verify", shader),
        (9, "no-shader", shader),
        (16, "build", ""),
        (19, "prelink", "first.a"),
        (22, "ld", ""),
        (23, "nm", "fixture/out/world-table-isolated.o"),
        (23, "blank", "fixture/out/world-table-isolated.o"),
        (25, "no-object", "fixture/out/world-table-isolated.o"),
    ] {
        if stage > 16 && !cfg!(target_os = "macos") {
            continue;
        }
        fs::write("mode", mode).unwrap();
        let error = build_archive(root, app, &worlds, target, out)
            .unwrap_err()
            .to_string();
        let detail = if mode == "blank" {
            "   \n".into()
        } else if mode.starts_with("no-") {
            std::io::Error::from_raw_os_error(2).to_string()
        } else {
            "tool refused\n".into()
        };
        emit(
            "refusal",
            json!([
                stage,
                false,
                "pkg",
                if stage < 10 { "ios-sim" } else { target },
                path,
                detail
            ]),
            error.into_bytes(),
            true,
        );
    }
    fs::write("mode", "").unwrap();
    for stdout in [
        r#"{"reason":"other","target":{"name":"exact_apple_world_table"},"filenames":["wrong.a"]}"#,
        r#"{"reason":"compiler-artifact","target":{"name":"other"},"filenames":["other.a"]}"#,
    ] {
        fs::write("stdout", stdout).unwrap();
        let error = build_archive(root, app, &worlds, target, out).unwrap_err().to_string();
        emit("artifact", json!([stdout]), error.into_bytes(), true);
    }
    fs::write("stdout", good).unwrap();
    fs::write(app.join("app.json"), "{").unwrap();
    let error = build_archive(root, app, &worlds, target, out)
        .unwrap_err()
        .to_string();
    emit(
        "app_contacts",
        json!(["{", frame(["world"]), "fixture/app/app.json"]),
        error.into_bytes(),
        true,
    );
    fs::write(
        app.join("app.json"),
        r#"{"apple":{"twoFingerWorlds":["world"]}}"#,
    )
    .unwrap();
    for (selected, sim) in [(false, true), (true, true), (true, false)] {
        fs::write("trace", "").unwrap();
        let mut args = vec![];
        let none = BTreeMap::new();
        link_if_selected(
            root,
            app,
            if selected { &worlds } else { &none },
            sim,
            out,
            &mut args,
        )
        .unwrap();
        if selected {
            let trace = fs::read_to_string("trace").unwrap();
            let build = trace.lines().find(|s| s.starts_with("build")).unwrap();
            args[0] = build.split('\0').nth(5).unwrap().to_owned();
        }
        emit("link", json!([selected, sim]), frame(args), false);
    }
}

#[test]
fn harvest_relative_paths() {
    use crate::{emit, frame, json};
    let app = Path::new("bare");
    fs::create_dir_all(app).unwrap();
    let doc = "[package]\nname='pkg'\n";
    fs::write(app.join("Cargo.toml"), doc).unwrap();
    let worlds = BTreeMap::from([("world".into(), "pkg".into())]);
    let (manifest, dirs) = table_crate_with_dirs(Path::new("base"), app, &worlds, app).unwrap();
    emit(
        "table",
        json!([
            doc,
            "bare",
            "base/apple/world",
            frame(["pkg", dirs["world"].to_str().unwrap()])
        ]),
        fs::read(manifest).unwrap(),
        false,
    );
}
