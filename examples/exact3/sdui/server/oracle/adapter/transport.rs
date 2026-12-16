use ss_bindings::routes::ffi as route;
fn write_http_chunk(stream: &mut TcpStream, data: &[u8]) -> std::io::Result<()> {
    let mut chunk = vec![0; ss_bindings::extent(data.len() + 12)];
    let r = route::ss_http_chunk(data, &mut chunk).unwrap();
    assert_eq!(r as u32, 0);
    if r == 0 {
        return Ok(());
    }
    stream.write_all(&chunk[..(r >> 32) as usize])?;
    stream.flush()
}
fn negotiation(
    query: &BTreeMap<String, String>,
    headers: &BTreeMap<String, String>,
) -> (&'static str, bool, Option<u64>, Option<u64>, Option<u64>) {
    let mut v = [0; 3];
    let header = |k: &str| headers.get(k).map(String::as_bytes).unwrap_or_default();
    let flags = route::ss_negotiate(
        query
            .get("section")
            .map(String::as_bytes)
            .unwrap_or_default(),
        header("accept"),
        header("x-exact-push-epoch"),
        header("x-exact-skeleton-id"),
        header("x-exact-last-seq"),
        &mut v,
    )
    .unwrap();
    (
        ["overview", "finance", "study"][(flags & 3) as usize],
        flags & 4 != 0,
        (flags & 8 != 0).then_some(v[0]),
        (flags & 16 != 0).then_some(v[1]),
        (flags & 64 != 0).then_some(v[2]),
    )
}

fn listeners() -> (TcpListener, TcpListener, u16, u16, String) {
    let mut args = std::env::args().skip(1);
    let mut state = [0; 6];
    let mut bind = vec![0; 9];
    let mut app = None;
    let mut sandbox = None;
    let mut step = route::ss_boot(0, 0, &[], &mut state, &mut bind).unwrap();
    loop {
        step = match step {
            1 => match args.next() {
                Some(arg) => {
                    bind.resize(bind.len().max(arg.len()), 0);
                    route::ss_boot(1, 0, arg.as_bytes(), &mut state, &mut bind).unwrap()
                }
                None => route::ss_boot(2, 0, &[], &mut state, &mut bind).unwrap(),
            },
            2 | 3 => {
                let addr = std::str::from_utf8(&bind[..state[5] as usize]).unwrap();
                let port = state[if step == 2 { 1 } else { 3 }];
                let listener = TcpListener::bind(format!("{addr}:{port}"));
                let local = listener.as_ref().ok().and_then(|l| l.local_addr().ok());
                let request = route::ss_boot(
                    if local.is_some() { 3 } else { 4 },
                    local.map_or(0, |a| a.port() as u32),
                    &[],
                    &mut state,
                    &mut bind,
                )
                .unwrap();
                if step == 2 {
                    app = Some(listener.expect("bind main SDUI demo listener"))
                } else {
                    sandbox = Some(listener.expect("bind cross-origin sandbox listener"))
                }
                request
            }
            4 => {
                bind.truncate(state[5] as usize);
                return (
                    app.unwrap(),
                    sandbox.unwrap(),
                    state[2] as u16,
                    state[4] as u16,
                    String::from_utf8(bind).unwrap(),
                );
            }
            5 => panic!("--port requires a number"),
            6 => panic!("--bind requires an IP address"),
            7 => panic!("valid port"),
            _ => panic!("listener startup failed"),
        }
    }
}
fn serve(listener: TcpListener, mut dispatch: impl FnMut(TcpStream)) {
    let mut step = route::ss_listener_step(0).unwrap();
    while step == 1 {
        let incoming = listener.accept();
        step = route::ss_listener_step(if incoming.is_ok() { 1 } else { 2 }).unwrap();
        if step == 2 {
            dispatch(incoming.unwrap().0);
            step = route::ss_listener_step(0).unwrap();
        }
    }
}
fn rewrite(source: &str, host: &str, port: u16, policy: bool) -> String {
    let mut b = vec![0; ss_bindings::extent(source.len() + 32)];
    loop {
        let n = route::ss_rewrite(
            source.as_bytes(),
            host.as_bytes(),
            port.into(),
            policy,
            &mut b,
        )
        .unwrap();
        if n != u32::MAX {
            b.truncate(n as usize);
            return String::from_utf8(b).unwrap();
        }
        b.resize(ss_bindings::grow(b.len()), 0);
    }
}

// Only the backing allocations live here. K owns the row format,
// ordering, path normalization and replacement policy.
struct SiteTable {
    bytes: Vec<u8>,
    dir: Vec<u64>,
}
impl SiteTable {
    fn new() -> Self {
        Self {
            bytes: Vec::new(),
            dir: vec![0; 2],
        }
    }
    fn insert(&mut self, key: &str, body: &[u8]) {
        self.bytes
            .resize(self.bytes.len() + key.len() + body.len(), 0);
        self.dir.resize(self.dir.len() + 2, 0);
        assert!(
            route::ss_site_store(key.as_bytes(), body, true, &mut self.bytes, &mut self.dir)
                .unwrap()
        );
    }
    fn get(&self, key: &str) -> Option<&[u8]> {
        let span = route::ss_site_lookup(&self.bytes, key.as_bytes(), &self.dir).unwrap();
        if span == u64::MAX {
            return None;
        }
        let at = span as u32 as usize;
        Some(&self.bytes[at..at + (span >> 32) as usize])
    }
}

fn stage_site(
    app_dir: &Path,
    display_host: &str,
    actual_port: u16,
) -> (tempfile::TempDir, SiteTable, SiteTable) {
    let mut built = None;
    let mut staged_app = PathBuf::new();
    let mut out_dir = PathBuf::new();
    let mut contract = String::new();
    let mut files = SiteTable::new();
    let mut css = Vec::new();
    let mut js = Vec::new();
    let mut policies = SiteTable::new();
    let mut cmd = route::ss_stage(0, true).unwrap();
    loop {
        let result = match cmd {
            1 => tempfile::tempdir().map(|tmp| {
                staged_app = tmp.path().join("app");
                out_dir = tmp.path().join("site");
                built = Some(tmp);
            }),
            2 => std::fs::create_dir_all(&staged_app),
            3 => std::fs::read_to_string(app_dir.join("app.contract")).map(|s| {
                contract = rewrite(&s, display_host, actual_port, false);
            }),
            4 => std::fs::write(staged_app.join("app.contract"), &contract),
            5 => std::fs::copy(app_dir.join("app.json"), staged_app.join("app.json")).map(|_| ()),
            6 => {
                let env = exact_static_web::build(&Build {
                    app: staged_app.clone(),
                    out: out_dir.clone(),
                    development: false,
                    fragment: None,
                });
                if env.exit_code == 0 {
                    Ok(())
                } else {
                    Err(std::io::Error::other(format!(
                        "failed to build apps/sdui-demo: {:?}",
                        env.findings
                    )))
                }
            }
            7 => {
                collect_files(&out_dir, &out_dir, &mut files);
                Ok(())
            }
            8 => std::fs::read(app_dir.join("web/demo.css")).map(|data| css = data),
            9 => std::fs::read(app_dir.join("web/demo-client.mjs")).map(|data| js = data),
            10 => {
                let mut digest = [0; 51];
                let n = route::ss_site_integrity(&js, &mut digest).unwrap() as usize;
                assert_eq!(n, digest.len());
                let integrity = std::str::from_utf8(&digest).unwrap();
                files.insert("demo.css", &css);
                files.insert("demo-client.mjs", &js);
                policy_table(&mut files, integrity, &mut policies)
            }
            11 => return (built.unwrap(), files, policies),
            _ => unreachable!(),
        };
        let next = route::ss_stage(cmd, result.is_ok()).unwrap();
        if next == 0 {
            panic!("site stage {cmd} failed: {:?}", result.err());
        }
        cmd = next;
    }
}

fn policy_table(files: &mut SiteTable, sri: &str, policies: &mut SiteTable) -> std::io::Result<()> {
    let invalid = || std::io::Error::new(std::io::ErrorKind::InvalidData, "invalid sdui-csp.json");
    let source = files.get("sdui-csp.json").ok_or_else(invalid)?;
    let n = source.len();
    let mut pool = vec![0; n];
    let mut pairs = vec![0; n];
    let r = host_ffi::ss_site_policies(
        source,
        &mut vec![0; n],
        &mut vec![0; ss_bindings::extent(n * 8 + 64)],
        &mut pool,
        &mut vec![0; ss_bindings::extent(n * 3 + 3)],
        &mut pairs,
    )
    .unwrap();
    if r as u32 != 0 {
        return Err(invalid());
    }
    let pairs = &pairs[..(r >> 32) as usize];
    let slack = sri.len() + 160;
    let mut scratch = vec![0; ss_bindings::extent(files.bytes.len() + slack)];
    files.bytes.resize(
        ss_bindings::extent(files.bytes.len() * 2 + n + slack * (pairs.len() / 2)),
        0,
    );
    policies.bytes.resize(n, 0);
    policies.dir.resize(2 + pairs.len(), 0);
    if !route::ss_site_apply(
        &pool,
        sri.as_bytes(),
        pairs,
        &mut files.bytes,
        &mut files.dir,
        &mut policies.bytes,
        &mut policies.dir,
        &mut scratch,
    )
    .unwrap()
    {
        return Err(invalid());
    }
    Ok(())
}
