fn dev_text(task: u32, x: u64, y: u64, s: &str, error: &str) -> String {
    String::from_utf8(response_bytes(96 + s.len() + error.len(), |d| {
        k::xcli_dev_text(task, x, y, s.as_bytes(), error.as_bytes(), d).unwrap()
    }))
    .unwrap()
}
pub(super) fn run_name() -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|v| v.as_millis() as u64)
        .unwrap_or(0);
    dev_text(1, std::process::id().into(), now, "", "")
}
impl DevServer {
    pub fn bind(app: PathBuf, requested_port: Option<u16>) -> Result<Self, String> {
        let mut st = [0; 4];
        let mut op = 0;
        let mut value = requested_port.map_or(0, |p| u32::from(p) + 1);
        let mut error = None;
        let mut listener = None;
        let mut pair = None;
        let mut run_id = String::new();
        let mut run_root = PathBuf::new();
        let mut web_root = PathBuf::new();
        let mut active = None;
        let mut worker = None;
        loop {
            op = k::xcli_server(op, value, error.is_none(), &mut st).unwrap();
            value = 0;
            match op {
                1 => match TcpListener::bind((dev_text(8, 0, 0, "", "").as_str(), st[1] as u16)) {
                    Err(e) => error = Some(e),
                    Ok(l) => {
                        listener = Some(l);
                        error = None;
                    }
                },
                2 => match listener.as_ref().unwrap().local_addr() {
                    Ok(addr) => value = addr.port().into(),
                    Err(e) => error = Some(e),
                },
                3 => error = listener.as_ref().unwrap().set_nonblocking(true).err(),
                4 => match shutdown_pair() {
                    Ok(p) => pair = Some(p),
                    Err(e) => error = Some(e),
                },
                5 => {
                    run_id = run_name();
                    web_root = app.join(dev_text(7, 0, 0, "", ""));
                }
                6 => prune_stale_runs(&web_root),
                7 => {
                    run_root = web_root.join(dev_text(2, 0, 0, &run_id, ""));
                    error = fs::create_dir_all(&run_root).err();
                }
                8 => {
                    let state = Arc::new(RwLock::new(ActiveState {
                        revision: dev_text(3, 0, 0, &run_id, ""),
                        dir: None,
                        routes: Arc::default(),
                        error_html: None,
                    }));
                    active = Some(state.clone());
                    let (stop, wake) = pair.take().unwrap();
                    let port = st[2] as u16;
                    let l = listener.take().unwrap();
                    worker = Some((
                        wake,
                        thread::spawn(move || serve_loop(l, port, state, stop)),
                    ));
                }
                9 => {
                    return Ok(Self {
                        app,
                        run_id,
                        run_root,
                        port: st[2] as u16,
                        publication: [0; 8],
                        session: Default::default(),
                        state: active.unwrap(),
                        worker,
                    })
                }
                10..=15 => {
                    return Err(dev_text(
                        op,
                        st[1].into(),
                        0,
                        &run_root.to_string_lossy(),
                        &error.unwrap().to_string(),
                    ))
                }
                _ => unreachable!(),
            }
        }
    }
    pub fn url(&self) -> String {
        dev_text(5, self.port.into(), 0, "", "")
    }
    #[cfg(test)]
    pub fn port(&self) -> u16 {
        self.port
    }
    pub fn rebuilds(&self) -> u64 {
        self.publication[1]
    }
    pub fn shutdown(&mut self) {
        let mut op = 0;
        let mut join = None;
        loop {
            op = k::xcli_shutdown(op, self.worker.is_some()).unwrap();
            match op {
                1 => {
                    let (wake, handle) = self.worker.take().unwrap();
                    drop(wake);
                    join = Some(handle);
                }
                2 => {
                    let _ = join.take().unwrap().join();
                }
                _ => return,
            }
        }
    }
}
impl Drop for DevServer {
    fn drop(&mut self) {
        self.shutdown()
    }
}
pub(super) fn prune_stale_runs(web_root: &Path) {
    let Ok(entries) = fs::read_dir(web_root) else {
        return;
    };
    for entry in entries.flatten() {
        let id = k::xcli_stale(entry.file_name().as_encoded_bytes(), std::process::id()).unwrap();
        if id == 0 {
            continue;
        }
        if k::xcli_prune(cfg!(unix), pid_alive((id - 1) as u32)).unwrap() {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
}
