fn build_android(
    request: &Request,
    release: bool,
    profile: DistributionProfile,
    mode: serde_json::Value,
) -> Result<Outcome, String> {
    let raw = request.string("profile");
    let dest = request.string("out");
    let facts = [
        release as u32,
        dest.is_some() as u32,
        request.flag("unsigned") as u32,
        raw.is_some() as u32,
        request.string("sdk").is_some() as u32,
        request.string("bundle-id").is_some() as u32,
        request.string("version").is_some() as u32,
        request.string("build-number").is_some() as u32,
        request.string("host-pack").is_some() as u32,
        request.flag("allow-unpinned-host-pack") as u32,
    ];
    let mut state = k::xcli_android_begin(&facts, raw.unwrap_or_default().as_bytes()).unwrap();
    let mode = serde_json::to_vec(&mode).unwrap();
    let mut raw_root = None;
    let mut root = PathBuf::new();
    let mut builder = PathBuf::new();
    let mut out = PathBuf::new();
    let mut stage = None;
    let mut apk = PathBuf::new();
    let mut path = String::new();
    let mut detail = String::new();
    let mut bytes = vec![];
    let mut stderr = vec![];
    let mut buf = vec![0; 512];
    loop {
        let n = loop {
            let n = k::xcli_android_packet(
                state, dest.unwrap_or_default().as_bytes(), &mode, path.as_bytes(),
                detail.as_bytes(), &bytes, profile.permits_native_code_ota(), &mut buf,
            ).unwrap();
            if n != -1 { break usize::try_from(n).unwrap(); }
            assert!(buf.len() < u32::MAX as usize);
            buf.resize(buf.len().saturating_mul(2).min(u32::MAX as usize), 0);
        };
        let mut r = Reader(&buf[..n]);
        let mut reply = 1;
        match state.step {
            1 => reply = request.cwd.join(std::str::from_utf8(r.0).unwrap()).is_file() as u32,
            2 => {
                raw_root = std::env::var_os(std::str::from_utf8(r.0).unwrap());
                reply = raw_root.is_some() as u32;
            }
            3 => {
                let relative = r.text();
                root = match state.root {
                    true => PathBuf::from(raw_root.take().unwrap()),
                    false => Path::new(env!("CARGO_MANIFEST_DIR")).join(relative),
                };
                builder = root.join(r.text());
                reply = builder.is_file() as u32;
            }
            4 => {
                out = request.cwd.join(std::str::from_utf8(r.0).unwrap());
                if let Err(e) = std::fs::create_dir_all(&out) {
                    path = out.display().to_string();
                    detail = e.to_string();
                    reply=0;
                }
            }
            5 => match tempfile::Builder::new().prefix(std::str::from_utf8(r.0).unwrap()).tempdir_in(&out) {
                Ok(dir) => stage = Some(dir),
                Err(e) => { detail=e.to_string(); reply=0; }
            },
            6 => {
                apk = stage.as_ref().unwrap().path().join(r.text());
                let mut command = std::process::Command::new(r.text());
                command.current_dir(&root).arg(&builder).arg(&request.cwd).arg(r.text()).arg(&apk);
                while !r.0.is_empty() { command.arg(r.text()); }
                match command.output() {
                    Err(e) => { detail=e.to_string(); reply=0; }
                    Ok(built) if !built.status.success() => {
                        detail=built.status.to_string();
                        stderr=built.stderr;
                        reply=2;
                    }
                    Ok(_) => {}
                }
            }
            7 => match std::fs::read(&apk) {
                Ok(data) => bytes=data,
                Err(e) => { detail=e.to_string(); reply=0; }
            },
            8 => {
                let target = out.join(std::str::from_utf8(r.0).unwrap());
                path = target.display().to_string();
                if let Err(e) = std::fs::rename(&apk,&target) { detail=e.to_string(); reply=0; }
            }
            9 => {
                let revision=std::str::from_utf8(r.take(64)).unwrap().to_owned();
                let count=r.num();
                let mut result=Outcome::new(serde_json::from_slice(r.take(count)).unwrap(),std::str::from_utf8(r.0).unwrap());
                result.artifacts.push(exact_op::Artifact { path, revision, bytes: bytes.len() as u64 });
                return Ok(result);
            }
            17 => {
                return Err(std::str::from_utf8(r.0).unwrap().to_owned()+&android_tail(&stderr));
            }
            10..=20 => return Err(std::str::from_utf8(r.0).unwrap().to_string()),
            _ => unreachable!(),
        }
        assert!(k::xcli_android_reply(&mut state,reply,&bytes).unwrap());
    }
}

fn android_tail(raw: &[u8]) -> String {
    let mut tmp = vec![0; raw.len().min(1024)];
    let mut data = vec![0; tmp.len()];
    loop {
        match k::xcli_android_stderr(raw, &mut tmp, &mut data).unwrap() {
            -1 => {
                let capacity = tmp.len().saturating_mul(2).clamp(8, u32::MAX as usize);
                assert!(capacity > tmp.len());
                tmp.resize(capacity,0);
                data.resize(capacity,0);
            }
            n => {
                data.truncate(usize::try_from(n).unwrap());
                return String::from_utf8(data).unwrap();
            }
        }
    }
}
