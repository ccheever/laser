use std::os::unix::ffi::OsStrExt;

fn raw(p: &Path) -> &[u8] {
    p.as_os_str().as_bytes()
}
fn path(s: &[u8]) -> &Path {
    Path::new(std::ffi::OsStr::from_bytes(s))
}
fn text(s: &[u8]) -> &str {
    std::str::from_utf8(s).unwrap()
}

fn failure(id: u32, n: i64, dst: &[u8]) -> Refusal {
    const IDS: [&str; 7] = [
        "contract-use-path",
        "contract-use-builtin",
        "contract-use-local",
        "contract-use-unreadable",
        "contract-use-package",
        "contract-use-standard-unavailable",
        "contract-use-package-outside",
    ];
    assert!(n <= -10, "resolution failed {n}");
    (
        IDS[id as usize],
        text(&dst[..(-10 - n) as usize]).to_owned(),
    )
}
impl Origin {
    fn tag(&self) -> u32 {
        match self {
            Origin::App => 0,
            Origin::Package { .. } => 1,
            Origin::Builtin => 2,
            Origin::Pinned(_) => 3,
        }
    }
    fn id(&self) -> &str {
        match self {
            Origin::Package { name, .. } | Origin::Pinned(name) => name,
            _ => "",
        }
    }
    pub(crate) fn root<'a>(&'a self, app: &'a Path) -> Option<&'a Path> {
        match cli_k::cli_source(self.tag(), false, self.id().as_bytes()).unwrap() {
            0 => Some(app),
            1 => {
                let Origin::Package { root, .. } = self else {
                    unreachable!()
                };
                Some(root)
            }
            _ => None,
        }
    }
}
impl Resolved {
    pub(crate) fn read(&self, app: &Path) -> io::Result<String> {
        self.read_in(None, app)
    }
    pub(crate) fn read_in(
        &self,
        policy: Option<&mut crate::workspace_policy::ActivePolicy>,
        app: &Path,
    ) -> io::Result<String> {
        let id = self.origin.id();
        match cli_k::cli_source(self.origin.tag(), true, id.as_bytes()).unwrap() {
            0 | 1 => read_under_in(policy, self.origin.root(app).unwrap(), &self.key),
            2 => {
                let mut dst = [0; 64];
                let n = cli_k::cli_builtin_read_error(&mut dst).unwrap();
                Err(exact_filesystem::refuse(text(&dst[..n as usize])))
            }
            3 => exact_module_schema::local::declaration(app, id)
                .map_err(|why| io::Error::new(io::ErrorKind::InvalidData, why)),
            4 => crate::workspace_policy::read_bounded_under(
                policy,
                &pinned_declarations(),
                &self.key,
                true,
            ),
            _ => unreachable!(),
        }
    }
}
pub(crate) fn pinned_declarations() -> PathBuf {
    let sdk = crate::root::sdk_root();
    let result = sdk.canonicalize();
    let canonical = result.as_deref().map(raw).unwrap_or_default();
    let mut tmp = vec![0; raw(sdk).len().max(canonical.len()) + 48];
    let mut dst = vec![0; tmp.len()];
    let n = cli_k::cli_registry_path(raw(sdk), canonical, result.is_ok(), &mut tmp, &mut dst).unwrap();
    path(&dst[..usize::try_from(n).expect("registry loan")]).into()
}

fn local_module(app: &Path, spec: &str, consulted: &mut Vec<PathBuf>) -> Result<Resolved, Refusal> {
    let mut state = [0; 3];
    let mut tmp = vec![0; raw(app).len() + spec.len() + 48];
    let mut dst = vec![0; tmp.len()];
    let mut reply = Ok(Vec::<PathBuf>::new());
    loop {
        let request = cli_k::cli_local_module(
            raw(app),
            spec.as_bytes(),
            reply.is_ok(),
            u32::try_from(reply.as_ref().map_or(0, Vec::len)).unwrap(),
            &mut state,
            &mut tmp,
            &mut dst,
        )
        .expect("K local module trap");
        let index = state[2] as usize;
        match request {
            1 => consulted.push(path(&dst[..index]).into()),
            2 => reply = exact_module_schema::local::inputs(app, spec),
            3 => consulted.push(reply.as_ref().unwrap()[index].clone()),
            4 => {
                return Ok(Resolved {
                    key: path(&dst[..index]).into(),
                    builtin: None,
                    origin: Origin::Pinned(spec.into()),
                });
            }
            5 => return Err(("contract-use-local", reply.unwrap_err())),
            _ => panic!("invalid K local request {request}"),
        }
    }
}

pub(crate) fn resolve_view_in(
    policy: Option<&mut crate::workspace_policy::ActivePolicy>,
    spec: &str,
    app: &Path,
    consulted: &mut Vec<PathBuf>,
    bounded: bool,
) -> Result<Resolved, Refusal> {
    dispatch(
        true,
        ResolveInputs {
            policy,
            contract_overlays: None,
        },
        spec,
        app,
        &Origin::App,
        app,
        consulted,
        bounded,
        &mut None,
    )
}
pub(crate) fn resolve_reading_in(
    inputs: ResolveInputs<'_>,
    spec: &str,
    dir: &Path,
    from: &Origin,
    app: &Path,
    consulted: &mut Vec<PathBuf>,
    bounded: bool,
    unreadable: &mut Option<Unreadable>,
) -> Result<Resolved, Refusal> {
    dispatch(
        false, inputs, spec, dir, from, app, consulted, bounded, unreadable,
    )
}
// Rust needs a static loan. Each cell materializes one K result once.
fn builtin(ordinal: u32) -> &'static str {
    static BODIES: [std::sync::OnceLock<String>; 2] = [const { std::sync::OnceLock::new() }; 2];
    BODIES[ordinal as usize - 1].get_or_init(|| {
        let needed = -cli_k::cli_builtin_bytes(ordinal, &mut []).unwrap();
        let mut bytes = vec![0; usize::try_from(needed).unwrap()];
        let n = cli_k::cli_builtin_bytes(ordinal, &mut bytes).unwrap();
        assert_eq!(n, needed);
        String::from_utf8(bytes).unwrap()
    })
}

fn dispatch(
    view: bool,
    inputs: ResolveInputs<'_>,
    spec: &str,
    dir: &Path,
    from: &Origin,
    app: &Path,
    consulted: &mut Vec<PathBuf>,
    bounded: bool,
    unreadable: &mut Option<Unreadable>,
) -> Result<Resolved, Refusal> {
    let mut info = [0; 3];
    let mut dst = vec![0; spec.len() * 2 + 256];
    let n = cli_k::cli_specifier(view, from.tag(), spec.as_bytes(), &mut dst, &mut info).unwrap();
    let root = from.root(app).unwrap_or(app);
    let mut policy = inputs.policy;
    let policy_root = policy.as_ref().map(|p| p.root.clone()).unwrap_or_default();
    match n {
        1 | 2 => Ok(Resolved {
            key: spec.into(),
            builtin: Some(builtin(n as u32)),
            origin: Origin::Builtin,
        }),
        3 => {
            let mut state = [0; 5];
            let mut status = 0;
            let mut target = vec![0; raw(dir).len() + spec.len() + 1];
            let mut folded = vec![0; target.len()];
            let mut key = PathBuf::new();
            let mut error = String::new();
            let overlays = inputs.contract_overlays;
            loop {
                dst.resize(
                    target.len() + raw(&key).len() + error.len() + from.id().len() + 256,
                    0,
                );
                let code = cli_k::cli_relative(
                    from.tag() == 1,
                    overlays.is_some_and(|o| !o.is_empty()),
                    policy.is_some(),
                    status,
                    spec.as_bytes(),
                    raw(dir),
                    raw(root),
                    from.id().as_bytes(),
                    raw(&policy_root),
                    raw(&key),
                    error.as_bytes(),
                    &mut state,
                    &mut target,
                    &mut folded,
                    &mut dst,
                )
                .unwrap();
                let p = path(&dst[..state[1] as usize]);
                match code {
                    1 | 2 => consulted.push(p.into()),
                    3 => match p.canonicalize() {
                        Ok(k) => {
                            key = k;
                            status = 0;
                        }
                        Err(e) => {
                            status = if e.kind() == io::ErrorKind::NotFound {
                                1
                            } else {
                                2
                            };
                            error = e.to_string();
                        }
                    },
                    4 => match crate::cx::missing_file_key(p) {
                        Some(k) => {
                            key = k;
                            status = 0;
                        }
                        None => status = 1,
                    },
                    5 => {
                        let mut keys = Vec::new();
                        let mut ends = Vec::new();
                        for path in overlays.unwrap().keys() {
                            keys.extend_from_slice(raw(path));
                            ends.push(u32::try_from(keys.len()).unwrap());
                        }
                        let found = cli_k::cli_overlay_lookup(
                            &ends,
                            &keys,
                            raw(p),
                            raw(&policy_root),
                            policy.is_some(),
                        )
                        .unwrap();
                        assert!(matches!(found, 0 | 1));
                        status = u32::from(found == 0);
                    }
                    6 => {
                        return Ok(Resolved {
                            key: p.into(),
                            builtin: None,
                            origin: from.clone(),
                        });
                    }
                    7 => *unreadable = Some(Unreadable::Path(p.into())),
                    _ => return Err(failure(state[4], code, &dst)),
                }
            }
        }
        4 => local_module(app, spec, consulted),
        5 => package_host(
            false,
            !view,
            bounded,
            spec,
            info,
            dir,
            app,
            root,
            policy.as_deref_mut(),
            consulted,
            unreadable,
        )
        .map(|p| p.0.unwrap()),
        _ => Err(failure(info[0], n, &dst)),
    }
}
pub(crate) fn member_declares(member: &Path, name: &str) -> bool {
    package_host(
        true,
        false,
        true,
        name,
        [0, name.len() as u32, name.len() as u32],
        member,
        member,
        member,
        None,
        &mut Vec::new(),
        &mut None,
    )
    .unwrap()
    .1
}

// K retains all ranges, progress and lookup state. A -1 completion asks
// for larger loans before any state change or I/O request is published.
fn package_host(
    member: bool,
    pins: bool,
    bounded: bool,
    spec: &str,
    info: [u32; 3],
    dir: &Path,
    app: &Path,
    importer: &Path,
    mut policy: Option<&mut crate::workspace_policy::ActivePolicy>,
    consulted: &mut Vec<PathBuf>,
    unreadable: &mut Option<Unreadable>,
) -> Result<(Option<Resolved>, bool), Refusal> {
    let policy_root = policy.as_ref().map(|p| p.root.clone()).unwrap_or_default();
    let sdk = crate::root::sdk_root();
    let mut state = [0; 32];
    state[7] = info[1];
    state[8] = info[2];
    let mut ok = true;
    let mut reply = Vec::new();
    let mut nodes = Vec::<u32>::new();
    let [
        mut arena,
        mut base,
        mut dst,
        mut buf,
        mut tmp,
        mut aux,
        mut value,
    ] = std::array::from_fn(|_| vec![0; 1024]);
    loop {
        let code = cli_k::cli_package(
            member,
            pins,
            bounded,
            policy.is_some(),
            ok,
            spec.as_bytes(),
            raw(dir),
            raw(app),
            raw(importer),
            raw(&policy_root),
            raw(sdk),
            &reply,
            &mut state,
            &mut arena,
            &mut base,
            &mut dst,
            &mut nodes,
            &mut buf,
            &mut tmp,
            &mut aux,
            &mut value,
        )
        .unwrap();
        if code == -1 {
            let count = (arena.len() * 2).max(reply.len() * 2 + 1024);
            for b in [
                &mut arena, &mut base, &mut dst, &mut buf, &mut tmp, &mut aux, &mut value,
            ] {
                b.resize(count, 0);
            }
            nodes.resize(nodes.len().max(reply.len() * 7), 0);
            continue;
        }
        let bytes = &dst[..state[1] as usize];
        let p = path(bytes);
        let slot = |i: usize| &arena[state[i] as usize..state[i + 1] as usize];
        let result = match code {
            1 => read_under_in(policy.as_deref_mut(), path(&base[..state[2] as usize]), p)
                .map(String::into_bytes),
            2 => p.canonicalize().map(|v| raw(&v).to_owned()),
            3 | 4 => {
                ok = if code == 3 {
                    p.is_file()
                } else {
                    p.is_symlink()
                };
                reply.clear();
                continue;
            }
            5 => std::fs::read_to_string(p).map(String::into_bytes),
            6 => {
                consulted.push(p.into());
                Ok(Vec::new())
            }
            7 => {
                *unreadable = Some(Unreadable::Export(text(bytes).into()));
                Ok(Vec::new())
            }
            8 | 9 => {
                let name = spec[..state[7] as usize].to_owned();
                let origin = if code == 8 {
                    Origin::Pinned(name)
                } else {
                    Origin::Package {
                        name,
                        version: text(slot(28)).into(),
                        root: path(&slot(26)[..state[16] as usize]).into(),
                        manifest: path(slot(26)).into(),
                    }
                };
                return Ok((
                    Some(Resolved {
                        key: p.into(),
                        builtin: None,
                        origin,
                    }),
                    false,
                ));
            }
            10 | 11 => return Ok((None, code == 11)),
            _ => return Err(failure(state[15], code, &dst)),
        };
        ok = result.is_ok();
        reply = result.unwrap_or_else(|e| e.to_string().into_bytes());
    }
}

pub(crate) fn package_design(
    policy: Option<&mut crate::workspace_policy::ActivePolicy>,
    root: &Path,
    manifest: &Path,
) -> Option<PackageDesign> {
    let json = crate::workspace_policy::read_for_diagnostics(policy, manifest)?;
    let mut nodes = vec![0; json.len() * 7];
    let [mut dst, mut buf, mut tmp, mut aux] =
        std::array::from_fn(|_| vec![0; json.len() + raw(root).len() + 128]);
    let mut meta = [0; 3];
    let status = cli_k::cli_inspect_manifest(
        3,
        json.as_bytes(),
        b"",
        raw(root),
        &mut nodes,
        &mut buf,
        &mut tmp,
        &mut aux,
        &mut dst,
        &mut meta,
    )
    .unwrap();
    if status < 0 {
        return None;
    }
    Some(PackageDesign {
        path: path(&dst[..status as usize]).into(),
        name: text(&aux[..meta[0] as usize]).into(),
        named: meta[1] != 0,
    })
}
