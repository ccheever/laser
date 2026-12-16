use crate::bridge::library as k;

fn dev_bytes(cap: usize, mut f: impl FnMut(&mut [u8]) -> i64) -> Vec<u8> {
    let mut bytes = vec![0; cap.max(1)];
    loop {
        match f(&mut bytes) {
            -1 => bytes.resize(bytes.len() * 2, 0),
            size => {
                bytes.truncate(size.try_into().unwrap());
                return bytes;
            }
        }
    }
}
fn line(tag: u32, x: u64, a: &str, b: &str, c: &str) -> String {
    String::from_utf8(dev_bytes(200 + a.len() + b.len() + c.len(), |d| {
        k::xcli_dev_line(tag, x, a.as_bytes(), b.as_bytes(), c.as_bytes(), d).unwrap()
    }))
    .unwrap()
}
fn label(tag: u32) -> String {
    line(tag, 0, "", "", "")
}
fn detail(tag: u32, s: &str) -> String {
    line(tag, 0, s, "", "")
}
fn dev_refusal(message: String, hint: bool) -> Outcome {
    let mut d = Diagnostic::new(ids::DEV_REFUSED, message).lost(label(17));
    if hint {
        d = d.expected(label(2))
    }
    Outcome::refused(vec![d.fix(Fix::command(
        label(9),
        Applicability::None,
        [label(6), label(7), label(8)],
    ))])
}
fn dev_outcome(
    once: bool,
    kind: u32,
    host: Option<&str>,
    url: Option<&str>,
    builds: u64,
    sim: Option<&HumanSimulator>,
    interactive: bool,
) -> Outcome {
    let (udid, name, runtime) = sim.map_or(("", "", ""), |s| {
        (s.udid.as_str(), s.name.as_str(), s.runtime.as_str())
    });
    let wire = dev_bytes(256, |d| {
        k::xcli_dev_result(
            url.is_some(),
            host.is_some(),
            sim.is_some(),
            interactive,
            builds,
            url.unwrap_or("").as_bytes(),
            host.unwrap_or("").as_bytes(),
            udid.as_bytes(),
            name.as_bytes(),
            runtime.as_bytes(),
            d,
        )
        .unwrap()
    });
    let text = match k::xcli_dev_finish(once, kind, sim.is_some(), url.is_some()).unwrap() {
        20 => line(20, 0, name, &dev_os_label(sim.unwrap()), udid),
        n => line(n, builds, url.unwrap_or(""), "", ""),
    };
    Outcome::new(serde_json::from_slice(&wire).unwrap(), text)
}

pub fn run(request: &Request) -> Outcome {
    let app = &request.cwd;
    let host = request.host;
    let pick = request.flag("pick");
    let once = request.flag("once");
    let sim = request.string("sim");
    let port = request.integer("port").map(|n| n as u16);
    let mut st = [0; 7];
    let mut op = 0;
    let mut ok = true;
    loop {
        op = k::xcli_dev(
            op,
            host.unwrap_or("").as_bytes(),
            once,
            request.flag("json"),
            request.flag("no-interactive"),
            pick,
            ok,
            &mut st,
        )
        .unwrap();
        match op {
            1 => ok = app.join(label(1)).is_file(),
            2 => ok = terminal::interactive_tty(),
            10 => {
                return Outcome::refused(vec![Diagnostic::new(ids::DEV_NO_APP, label(10))
                    .lost(label(14))
                    .expected(label(15))
                    .fix(Fix::command(
                        label(16),
                        Applicability::None,
                        [label(6), label(7), label(8)],
                    ))])
            }
            11..=13 => return dev_refusal(label(op), true),
            14 | 15 => return run_once(app, host, sim, &mut st),
            16 => return dev_interactive(app, host, sim, port, pick, &mut st),
            _ => unreachable!(),
        }
    }
}
fn run_once(app: &Path, host: Option<&str>, sim: Option<&str>, st: &mut [u32]) -> Outcome {
    let mut op = st[0];
    let mut ok = true;
    let mut error = String::new();
    let mut target = None;
    let mut dir = PathBuf::new();
    let mut findings = Vec::new();
    loop {
        op = k::xcli_dev_once(op, ok, findings.len().try_into().unwrap(), st).unwrap();
        match op {
            1 => {
                if let Err(e) =
                    exact_macos::build::build_or_stamp_dev_host(app, &app.join(label(3)))
                {
                    ok = false;
                    error = e.to_string()
                }
            }
            2 => {
                dir = app.join(label(4)).join(detail(5, &server::run_name()));
                let e = exact_static_web::build_unmeasured(&exact_static_web::Build {
                    app: app.to_path_buf(),
                    out: dir.clone(),
                    development: true,
                    fragment: None,
                });
                ok = e.verdict == Verdict::Pass;
                error = e.text;
                findings = e.findings;
            }
            3 => {
                let _ = fs::remove_dir_all(&dir);
            }
            4 => {
                let i = st[5] as usize;
                let value = crate::render::dev_diagnostic(&findings[i]);
                if i == 0 {
                    error = value
                } else {
                    error.push_str(&detail(37, &value))
                }
            }
            5 => match resolve_simulator_noninteractive(app, sim) {
                Ok(s) => {
                    target = Some(s);
                    ok = true;
                }
                Err(e) => {
                    error = e;
                    ok = false;
                }
            },
            6 | 7 => return dev_refusal(error, op == 7),
            8 => return dev_outcome(true, st[1], host, None, 1, target.as_ref(), false),
            _ => unreachable!(),
        }
    }
}
fn dev_interactive(
    app: &Path,
    host: Option<&str>,
    sim: Option<&str>,
    port: Option<u16>,
    pick: bool,
    st: &mut [u32],
) -> Outcome {
    let mut inputs = InputWatch::new(app);
    let mut server = None;
    let mut term = None;
    let mut ios = None;
    let mut mac = None;
    let mut last = None;
    let mut url = None;
    let mut builds = 0;
    let mut interactive = false;
    let mut op = 16;
    let mut error = String::new();
    let mut stdin = None;
    loop {
        let mut ok = true;
        let mut key = 0;
        let mut ms = 0;
        match op {
            16 => {}
            17 => inputs.watch_macos(),
            18 | 40 => last = Some(Instant::now()),
            19 | 30 => match DevServer::bind(app.to_path_buf(), port) {
                Ok(s) => server = Some(s),
                Err(e) => {
                    error = e;
                    ok = false;
                }
            },
            20 | 31 => {
                let s = server.as_mut().unwrap();
                let result = s.rebuild();
                eprintln!("{}", detail(23, &s.url()));
                report_build(&mut inputs, result);
            }
            21 => {
                match TerminalGuard::enter() {
                    Ok(guard) if guard.is_raw() => term = Some(guard),
                    Ok(_) => {}
                    Err(e) => eprintln!("{}", detail(24, &e.to_string())),
                }
                ok = term.is_some();
                interactive = ok;
            }
            22 => {
                ios = Some(IosRunner::new(app.to_path_buf()));
                mac = Some(MacosRunner::new(app.to_path_buf()));
            }
            23 | 33 => {
                let u = server.as_ref().unwrap().url();
                if op == 33 {
                    eprintln!("{}", detail(27, &u))
                }
                open_browser(&u);
            }
            24 | 25 => {
                let result = if op == 24 {
                    ios.as_mut().unwrap().launch(sim, pick, &mut term)
                } else {
                    mac.as_mut().unwrap().launch(&mut inputs)
                };
                if let Err(e) = result {
                    error = e;
                    ok = false
                }
            }
            26 | 38 => eprintln!("{}", label(25)),
            27 => {
                let mut byte = [0];
                match stdin.get_or_insert_with(io::stdin).read(&mut byte) {
                    Ok(0) => {}
                    Ok(_) => key = byte[0].into(),
                    Err(_) => ok = false,
                }
            }
            28 => thread::sleep(Duration::from_millis(200)),
            32 => eprintln!("{}", detail(26, &error)),
            34 => {
                inputs.watch_macos();
                if let Err(e) = mac.as_mut().unwrap().launch(&mut inputs) {
                    eprintln!("{}", detail(28, &e))
                }
            }
            35 | 36 => {
                let arg = if op == 36 { None } else { sim };
                if let Err(e) = ios.as_mut().unwrap().launch(arg, op == 36, &mut term) {
                    eprintln!("{}", detail(29, &e))
                }
            }
            37 => {
                if let Err(e) = ios.as_mut().unwrap().toggle_logs() {
                    eprintln!("{}", detail(30, &e))
                }
            }
            39 => ms = last.unwrap().elapsed().as_millis() as u64,
            41 => {
                let ios = ios.as_mut().unwrap();
                let mac = mac.as_mut().unwrap();
                inputs.rebuild(st[5] != 0, |inputs| {
                    let mut next = 0;
                    loop {
                        next = k::xcli_dev_rebuild(
                            next,
                            server.is_some(),
                            ios.is_active(),
                            mac.is_active(),
                        )
                        .unwrap();
                        match next {
                            1 => eprintln!("{}", label(31)),
                            2 => report_build(inputs, server.as_mut().unwrap().rebuild()),
                            3 => {
                                if let Err(e) = ios.reload() {
                                    eprintln!("{}", detail(29, &e))
                                }
                            }
                            4 => {
                                if let Err(e) = mac.reload(inputs) {
                                    eprintln!("{}", detail(28, &e))
                                }
                            }
                            _ => break,
                        }
                    }
                })
            }
            43 => ios.as_mut().unwrap().stop_logs(),
            44 => {
                let m = mac.as_mut().unwrap();
                m.stop();
                builds = m.rebuilds()
            }
            45 => term.take().unwrap().restore(),
            46 => {
                let mut s = server.take().unwrap();
                url = Some(s.url());
                builds = s.rebuilds();
                s.shutdown()
            }
            91 => {
                return dev_outcome(
                    false,
                    st[1],
                    host,
                    url.as_deref(),
                    builds,
                    ios.as_ref().unwrap().active_sim.as_ref(),
                    interactive,
                )
            }
            92 => return dev_refusal(error, false),
            _ => unreachable!(),
        }
        op = k::xcli_dev_step(op, ok, key, ms, st).unwrap();
    }
}

fn open_browser(url: &str) {
    let kind = k::xcli_browser(std::env::consts::OS.as_bytes()).unwrap();
    if kind != 0 {
        let _ = Command::new(label(33 + kind))
            .arg(url)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
}
fn report_build(inputs: &mut InputWatch, outcome: server::BuildOutcome) {
    inputs.observe(SourceTarget::Web, outcome.source_paths, outcome.passed);
    let mut i = 0;
    loop {
        match k::xcli_dev_report(
            outcome.passed,
            i,
            outcome.warnings.len().try_into().unwrap(),
        )
        .unwrap()
        {
            32 => eprintln!("{}", detail(32, &outcome.revision)),
            33 => eprintln!("{}", line(33, 0, &outcome.revision, &outcome.summary, "")),
            1 => eprintln!("{}", outcome.warnings[i as usize - 1]),
            _ => return,
        }
        i += 1;
    }
}
