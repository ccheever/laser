fn sw_about(field: u32) -> String {
    let mut bytes = [0; 8];
    let n = k::sw_about(field, &mut bytes).unwrap();
    String::from_utf8(bytes[..n as usize].to_vec()).unwrap()
}
impl Web {
    fn sw_start_driver(
        app: &Path,
        scratch: &Path,
        session_id: &str,
        helper: &Path,
        dir: PathBuf,
        sources: Sources,
        mut design: exact_static_web::Design,
        current_design: String,
        source_revision: String,
    ) -> Result<Self, String> {
        use exact_session_host::lease;
        let mut request = 0;
        let mut error = None;
        let mut registry: Option<lease::Registry> = None;
        let mut holder: Option<lease::Holder> = None;
        let mut directory: Option<lease::Claim> = None;
        let mut receipt = None;
        let mut build = None;
        let mut process = None;
        let mut reclaimed = false;
        let mut exists = false;
        loop {
            request = k::sw_start(request, error.is_none(), reclaimed, exists).unwrap();
            let result = match request {
                1 => lease::Registry::machine().map(|r| registry = Some(r)),
                2 => lease::Holder::current(
                    scratch
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or(session_id),
                    app,
                )
                .map(|h| holder = Some(h)),
                3 => registry
                    .as_ref()
                    .unwrap()
                    .claim(
                        &format!("web-directory:{}", dir.display()),
                        holder.clone().unwrap(),
                        None,
                    )
                    .map(|d| {
                        reclaimed = d.reclaimed;
                        exists = reclaimed && dir.exists();
                        directory = Some(d)
                    }),
                4 => std::fs::remove_dir_all(&dir).map_err(|e| e.to_string()),
                5 => std::fs::create_dir(&dir).map_err(|e| {
                    format!("Session {session_id} lease: {e}; close its holder or use another id")
                }),
                6 => exact_session_host::stage::advance(&dir, "compile"),
                7 => {
                    let built = design.publish(&dir.join("publication"));
                    if built.exit_code != 0 {
                        Err(format!("Development publication: {:?}", built.findings))
                    } else {
                        receipt = Some(built.receipt.input);
                        Ok(())
                    }
                }
                8 => build::key(&receipt.as_ref().unwrap()["inputs_sha256"]).map(|key| {
                    build = Some(build::launched(format!("{session_id}/publication"), key))
                }),
                9 => exact_session_host::stage::advance(&dir, "launch"),
                10 => Self::spawn(helper, &dir, session_id, sources.revision(), "publication")
                    .map(|p| process = Some(p)),
                11 => break,
                13 => {
                    let _ = std::fs::remove_dir_all(&dir);
                    Ok(())
                }
                14 => return Err(error.unwrap()),
                _ => unreachable!(),
            };
            if let Err(e) = result {
                error = Some(e);
            }
        }
        let (child, input, output) = process.unwrap();
        let build = build.unwrap();
        let mut host = Self {
            launch_key: build.key.clone(),
            build,
            about: About {
                design: source_revision,
                host: sw_about(0),
                platform: Some(sw_about(1)),
                refuses: vec![sw_about(2)],
            },
            helper: helper.into(),
            child,
            input,
            output,
            pipe_failed: false, fields: [0;15], text:Vec::new(), payload:Default::default(),
            dir,
            design,
            launched_sources: sources.clone(),
            sources,
            shifts: vec![],
            launched_design: current_design.clone(),
            current_design,
            closed: false,
            offer: None,
            session: k::SwSession::default(),
            recovery: None,
            replacement: None,
            recovered: None,
            holder: holder.unwrap(),
            leases: vec![directory.unwrap()],
        };
        assert_eq!(host.tick(0, 0, Revisions::default()), 1);
        let ready = host.read();
        request = k::sw_start(request, ready.is_ok(), false, false).unwrap();
        let ready = ready?;
        assert_eq!(request, 12);
        let port = host
            .claim_port(sw_value(host.payload.port))
            .map_err(|e| format!("Web launch: {ready}; {e}"));
        request = k::sw_start(request, port.is_ok(), false, false).unwrap();
        host.leases.push(port?);
        assert_eq!(request, 0);
        Ok(host)
    }
}
