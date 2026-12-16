struct MacosRunner {
    app: PathBuf,
    cache_dir: PathBuf,
    state: [u64; 7],
    current_bundle: Option<PathBuf>,
    child: Option<Child>,
}
impl MacosRunner {
    fn new(app: PathBuf) -> Self {
        let cache_dir = app.join(label(3));
        Self {
            app,
            cache_dir,
            state: [0; 7],
            current_bundle: None,
            child: None,
        }
    }
    fn is_active(&self) -> bool {
        self.state[1] != 0
    }
    fn rebuilds(&self) -> u64 {
        self.state[5]
    }
    fn launch(&mut self, inputs: &mut InputWatch) -> Result<(), String> {
        self.drive(0, Some(inputs))
    }
    fn reload(&mut self, inputs: &mut InputWatch) -> Result<(), String> {
        self.drive(1, Some(inputs))
    }
    fn stop(&mut self) {
        let _ = self.drive(2, None);
    }
    fn prune_generation_bundle(cache: &Path, bundle: &Path) {
        let parent = bundle.parent();
        let name = |p: &Path| {
            p.file_name()
                .unwrap_or_default()
                .as_encoded_bytes()
                .to_vec()
        };
        let kind = k::xcli_mac_bundle(
            parent == Some(cache),
            parent.and_then(Path::parent) == Some(cache),
            &parent.map(name).unwrap_or_default(),
            &name(bundle),
        )
        .unwrap();
        match kind {
            1 => {
                let _ = fs::remove_dir_all(parent.unwrap());
            }
            2 => {
                let _ = fs::remove_dir_all(bundle);
            }
            _ => {}
        }
    }
    fn drive(&mut self, task: u32, mut inputs: Option<&mut InputWatch>) -> Result<(), String> {
        let mut op = 0;
        let mut paths = vec![];
        let mut error = String::new();
        let mut product = None;
        let mut candidate = None;
        let mut old_child = None;
        let mut old_bundle = None;
        let mut different = false;
        let mut ok = true;
        loop {
            op = k::xcli_mac(task, op, ok, different, &mut self.state).unwrap();
            match op {
                1 => eprintln!("{}", label(61)),
                2 => {
                    let result = exact_macos::build::build_dev_generation_observing(
                        &self.app,
                        &self.cache_dir,
                        Some(self.state[2] + 1),
                        Some(&mut paths),
                    );
                    ok = result.is_ok();
                    match result {
                        Ok(p) => product = Some(p),
                        Err(e) => error = e.to_string(),
                    }
                }
                3 => inputs.as_mut().unwrap().observe(
                    SourceTarget::Macos,
                    std::mem::take(&mut paths),
                    ok,
                ),
                4 => {
                    match Command::new(&product.as_ref().unwrap().executable)
                        .stdout(Stdio::null())
                        .stderr(Stdio::inherit())
                        .spawn()
                    {
                        Ok(child) => {
                            candidate = Some(child);
                            ok = true;
                        }
                        Err(e) => {
                            error = e.to_string();
                            ok = false;
                        }
                    }
                }
                5 => Self::prune_generation_bundle(
                    &self.cache_dir,
                    &product.as_ref().unwrap().bundle,
                ),
                6 => {
                    return Err(line(
                        62,
                        0,
                        &product.as_ref().unwrap().executable.to_string_lossy(),
                        &error,
                        "",
                    ))
                }
                7 => {
                    old_child = self.child.replace(candidate.take().unwrap());
                    old_bundle = self.current_bundle.replace(product.take().unwrap().bundle);
                    different = old_bundle != self.current_bundle;
                }
                8 => {
                    let _ = old_child.as_mut().unwrap().kill();
                }
                9 => {
                    let _ = old_child.take().unwrap().wait();
                }
                10 => Self::prune_generation_bundle(&self.cache_dir, old_bundle.as_ref().unwrap()),
                11 => eprintln!(
                    "{}",
                    line(
                        63,
                        self.child.as_ref().unwrap().id().into(),
                        &self.current_bundle.as_ref().unwrap().to_string_lossy(),
                        "",
                        ""
                    )
                ),
                12 => return Ok(()),
                13 => return Err(error),
                14 => {
                    let _ = self.child.as_mut().unwrap().kill();
                }
                15 => {
                    let _ = self.child.take().unwrap().wait();
                }
                _ => unreachable!(),
            }
        }
    }
}
impl Drop for MacosRunner {
    fn drop(&mut self) {
        self.stop()
    }
}

struct IosRunner {
    app: PathBuf,
    run_root: PathBuf,
    current: Option<Publication>,
    active_sim: Option<HumanSimulator>,
    log_child: Option<Child>,
    state: [u64; 9],
}

fn generation(tag: u32, n: u64, s: &str) -> String {
    String::from_utf8(dev_bytes(64 + s.len(), |d| {
        k::xcli_dev_text(tag, n, 0, s.as_bytes(), &[], d).unwrap()
    }))
    .unwrap()
}

impl IosRunner {
    fn new(app: PathBuf) -> Self {
        let run_root = app
            .join(label(66))
            .join(generation(2, 0, &server::run_name()));
        Self {
            app,
            run_root,
            current: None,
            active_sim: None,
            log_child: None,
            state: [0; 9],
        }
    }
    fn is_active(&self) -> bool {
        self.state[2] != 0
    }
    fn launch(
        &mut self,
        query: Option<&str>,
        pick: bool,
        term: &mut Option<TerminalGuard>,
    ) -> Result<(), String> {
        self.drive(0, query, pick, term)
    }
    fn reload(&mut self) -> Result<(), String> {
        self.drive(1, None, false, &mut None)
    }
    fn toggle_logs(&mut self) -> Result<(), String> {
        self.drive(2, None, false, &mut None)
    }
    fn stop_logs(&mut self) {
        let _ = self.drive(3, None, false, &mut None);
    }
    fn dir(&self, n: u64) -> PathBuf {
        self.run_root.join(generation(4, n, ""))
    }
    fn drive(
        &mut self,
        task: u32,
        query: Option<&str>,
        pick: bool,
        term: &mut Option<TerminalGuard>,
    ) -> Result<(), String> {
        let mut op = 0;
        let mut error = None;
        let mut has = false;
        let mut selected = None;
        let mut pending = None;
        let mut pid = 0;
        loop {
            op = k::xcli_dev_ios(task, op, error.is_none(), has, pid, &mut self.state).unwrap();
            has = false;
            match op {
                1 => match Resident::preflight(&label(64), &self.app) {
                    Ok(v) => has = v.is_some(),
                    Err(e) => error = Some(e.to_string()),
                },
                2 => match select_device(&self.app, query, pick, term) {
                    Ok(s) => {
                        has = s.is_some();
                        selected = s
                    }
                    Err(e) => error = Some(e),
                },
                3 => eprintln!("{}", label(53)),
                4 => self.active_sim = selected.take(),
                5 => server::prune_stale_runs(&self.app.join(label(66))),
                6 => {
                    if let Err(e) = fs::create_dir_all(&self.run_root) {
                        error = Some(line(
                            67,
                            0,
                            &self.run_root.to_string_lossy(),
                            &e.to_string(),
                            "",
                        ))
                    }
                }
                7 | 16 => {
                    let sim = self.active_sim.as_ref().unwrap();
                    let suffix = self.state[8]
                        .checked_sub(1)
                        .map(|p| line(57, p, "", "", ""))
                        .unwrap_or_default();
                    eprintln!(
                        "{}",
                        line(
                            if op == 7 { 55 } else { 56 },
                            0,
                            &sim.name,
                            &dev_os_label(sim),
                            &suffix
                        )
                    );
                }
                8 => match Resident::launch_with(
                    &label(64),
                    &self.dir(self.state[1]),
                    &self.app,
                    |_| Ok(()),
                ) {
                    Ok(p) => pending = Some(p),
                    Err(e) => error = Some(e.to_string()),
                },
                9 => {
                    error = interactive::boot_and_raise(self.active_sim.as_ref().unwrap())
                        .err()
                        .map(|e| e.to_string())
                }
                10 => match interactive::launch_interactive(
                    self.active_sim.as_ref().unwrap(),
                    pending.as_ref().unwrap(),
                    &label(65),
                ) {
                    Ok(p) => pid = p.map_or(0, |p| u64::from(p) + 1),
                    Err(e) => error = Some(e.to_string()),
                },
                11 => self.current = pending.take(),
                12 => {
                    let _ = fs::remove_dir_all(self.dir(self.state[7]));
                }
                13 => {
                    let _ = self.log_child.as_mut().unwrap().kill();
                }
                14 => {
                    let _ = self.log_child.take().unwrap().wait();
                }
                15 => match interactive::spawn_log_stream(
                    &self.active_sim.as_ref().unwrap().udid,
                    self.state[8].checked_sub(1).map(|n| n as u32),
                ) {
                    Ok(c) => self.log_child = Some(c),
                    Err(e) => error = Some(e.to_string()),
                },
                17 => eprintln!("{}", label(60)),
                18 => eprintln!("{}", label(58)),
                19 => return Ok(()),
                20 => return Err(error.unwrap()),
                21 => return Err(label(59)),
                22 => return Err(label(52)),
                _ => unreachable!(),
            }
        }
    }
}
impl Drop for IosRunner {
    fn drop(&mut self) {
        self.stop_logs()
    }
}
