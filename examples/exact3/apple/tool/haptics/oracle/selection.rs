fn packed(p: &Patterns) -> Vec<u8> {
    let mut result = vec![p.audio as u8, p.cues.len().try_into().unwrap()];
    for (kind, path) in &p.cues {
        result.push(
            exact_plan::HAPTIC_KINDS
                .iter()
                .position(|&x| x == kind)
                .unwrap() as u8,
        );
        field(&mut result, path.as_bytes());
    }
    for (name, bytes) in &p.files {
        field(&mut result, name.as_bytes());
        field(&mut result, bytes);
    }
    result
}
fn field(dst: &mut Vec<u8>, bytes: &[u8]) {
    dst.extend((bytes.len() as u32).to_le_bytes());
    dst.extend(bytes);
}
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn links(config: &Patterns) {
    for (actions, native) in [
        (None, false),
        (None, true),
        (Some("exact_clock_shown_"), false),
        (Some("exact_worker_"), true),
        (Some(""), false),
    ] {
        let (mut h, mut s, mut paths) = Default::default();
        config.link(actions, native, &mut h, &mut s, &mut paths);
        let mut frame = String::new();
        for path in paths {
            frame.push_str(path.file_name().unwrap().to_str().unwrap());
            frame.push('\n');
        }
        frame.push('\0');
        frame.push_str(&h);
        frame.push('\0');
        frame.push_str(&s);
        println!(
            "VECTOR {}",
            json!(["link", hex(&packed(config)), actions, native, frame])
        );
    }
}
#[test]
fn haptic_vectors_bindings() {
    let dir = tempfile::tempdir().unwrap();
    let app = dir.path();
    let path = "haptics/tap.ahap";
    let wave = "haptics/tap.wav";
    let nested = "haptics/effects/tap.ahap";
    let first = "haptics/first.ahap";
    let clean = r#"{"Version":1,"Pattern":[{"Event":{"Time":0,"EventType":"HapticTransient"}}]}"#;
    fs::create_dir_all(app.join("haptics/effects")).unwrap();
    for (name, bytes) in [
        (first, clean),
        (path, MIXED),
        (nested, MIXED),
        (wave, "audio"),
        ("haptics/x\".ahap", clean),
        ("haptics/broken.ahap", "{}"),
    ] {
        fs::write(app.join(name), bytes).unwrap();
    }
    let record = |manifest: Value, reads: &[&str], emit: bool| {
        let actual = Patterns::read(app, &manifest);
        let value = manifest.pointer("/apple/haptics");
        let mapping = value.is_none_or(Value::is_object);
        let mut bindings = Vec::new();
        if let Some(map) = value.and_then(Value::as_object) {
            for (kind, file) in map {
                field(&mut bindings, kind.as_bytes());
                field(&mut bindings, file.as_str().unwrap_or_default().as_bytes());
            }
        }
        let mut log = Vec::new();
        for name in reads {
            let mut request = vec![3];
            request.extend((log.len() as u32).to_le_bytes());
            request.extend(name.as_bytes());
            println!(
                "VECTOR {}",
                json!(["select", mapping, hex(&bindings), hex(&log), hex(&request)])
            );
            log.extend((log.len() as u32).to_le_bytes());
            field(&mut log, name.as_bytes());
            let found = fs_confined::join_confined(app, Path::new(name))
                .and_then(|p| fs_confined::read_no_follow(&p));
            log.push(found.is_err() as u8);
            let bytes = found.unwrap_or_else(|err| {
                err.to_string()
                    .replace(app.to_str().unwrap(), "$APP")
                    .into_bytes()
            });
            field(&mut log, &bytes);
        }
        let response = match actual {
            Ok(p) => {
                if emit {
                    links(&p);
                }
                packed(&p)
            }
            Err(e) => {
                let mut r = vec![2];
                r.extend(e.replace(app.to_str().unwrap(), "$APP").as_bytes());
                r
            }
        };
        println!(
            "VECTOR {}",
            json!(["select", mapping, hex(&bindings), hex(&log), hex(&response)])
        );
        println!(
            "VECTOR {}",
            json!(["manifest", manifest.to_string(), hex(&log), hex(&response)])
        );
    };
    record(json!({}), &[], true);
    for h in [
        json!([]),
        json!(false),
        json!({"success":null}),
        json!({"fanfare":path}),
        json!({"impact-light":42}),
    ] {
        record(json!({"apple":{"haptics":h}}), &[], false);
    }
    for bad in [
        "../tap.ahap",
        "/tap.ahap",
        "haptics/x.txt",
        "haptics/a:b.ahap",
        "haptics/a\\b.ahap",
        "haptics/\u{0085}.ahap",
        "haptics/\n.ahap",
    ] {
        record(manifest(bad), &[], false);
    }
    for bad in [
        "haptics/../tap.ahap",
        "haptics/missing.ahap",
        "haptics/broken.ahap",
    ] {
        record(manifest(bad), &[bad], false);
    }
    record(manifest(nested), &[nested, wave], true);
    record(manifest("haptics/x\".ahap"), &["haptics/x\".ahap"], true);
    record(
        json!({"apple":{"haptics":{"impact":path}}}),
        &[path, wave],
        true,
    );
    record(
        json!({"apple":{"haptics":{"impact":first,"impact-medium":path}}}),
        &[first],
        false,
    );
    let all: BTreeMap<_, _> = exact_plan::HAPTIC_KINDS
        .into_iter()
        .filter(|k| *k != "impact")
        .map(|k| (k, path))
        .collect();
    record(
        json!({"apple":{"haptics":all}}),
        &[path, wave].repeat(all.len()),
        true,
    );
    // H: eight bytes ends in '/', nine is the shortest usable waveform.
    let short = "haptics/a.ahap";
    for name in ["haptics", "haptics/", "haptics/w", "haptics/ww"] {
        fs::write(app.join(short), MIXED.replace(wave, name)).unwrap();
        if name.len() <= 8 {
            record(manifest(short), &[short], false);
        } else {
            fs::write(app.join(name), "audio").unwrap();
            record(manifest(short), &[short, name], false);
        }
    }
    fs::remove_file(app.join(wave)).unwrap();
    record(manifest(path), &[path, wave], false);
    for bad in [
        "../tap.wav",
        "file:///tmp/tap.wav",
        "haptics/clip.wav/",
        "haptics/clip.wav/.",
        "haptics/../tap.wav",
    ] {
        fs::write(app.join(path), MIXED.replace(wave, bad)).unwrap();
        if bad == "haptics/../tap.wav" {
            record(manifest(path), &[path, bad], false);
        } else {
            record(manifest(path), &[path], false);
        }
    }
    fs::write(app.join(path), MIXED).unwrap();
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("../outside.wav", app.join(wave)).unwrap();
        record(manifest(path), &[path, wave], false);
        let escape = "haptics/escape/haptics/tap.ahap";
        std::os::unix::fs::symlink("..", app.join("haptics/escape")).unwrap();
        record(manifest(escape), &[escape], false);
    }
}
