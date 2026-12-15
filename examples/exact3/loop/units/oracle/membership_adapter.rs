impl Scope {
    fn lo_membership(
        &self,
        args: &[&str],
        relative: impl FnOnce(&str) -> Option<PathBuf>,
        resolve: impl FnOnce(&Path) -> Option<PathBuf>,
    ) -> bool {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;
        #[cfg(test)]
        if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("membership") {
            return false;
        }
        let manifests = option_values(args, "--manifest-path", "--manifest-path");
        let word = manifests.first().copied().unwrap_or_default();
        let count = u32::try_from(manifests.len()).unwrap();
        let root = self.root.as_os_str().as_bytes();
        let mut path = PathBuf::new();
        let mut answer = PathBuf::new();
        let mut joined = Vec::new();
        let mut workspaces = Vec::new();
        let mut members = Vec::new();
        let mut packages = Vec::new();
        let mut text = Vec::new();
        let mut request = Some(relative);
        let mut canonicalize = Some(resolve);
        let mut action = 0;
        for _ in 0..4 {
            let code = super::lo_port::ffi::lo_units_membership(
                action,
                count,
                root,
                word.as_bytes(),
                path.as_os_str().as_bytes(),
                answer.as_os_str().as_bytes(),
                &workspaces,
                &members,
                &packages,
                &text,
                &mut joined,
            )
            .unwrap();
            let n = (code >> 32) as usize;
            match code as u32 {
                0 => return false,
                1 => return true,
                2 => {
                    path = request.take().unwrap()(word).unwrap_or_default();
                    action = 1;
                }
                3 => {
                    let arg = Path::new(OsStr::from_bytes(&joined[..n]));
                    answer = canonicalize.take().unwrap()(arg).unwrap_or_default();
                    let mut span = |s: &[u8]| {
                        let key = (text.len() as u64) << 32 | s.len() as u64;
                        text.extend_from_slice(s);
                        key
                    };
                    for w in &self.workspaces {
                        let start = members.len();
                        for (manifest, name) in &w.members {
                            members.push(span(manifest.as_os_str().as_bytes()));
                            members.push(span(name.as_bytes()));
                        }
                        workspaces.push(span(w.manifest.as_os_str().as_bytes()));
                        workspaces.push((start as u64) << 32 | (members.len() - start) as u64);
                    }
                    packages.extend(
                        option_values(args, "--package", "-p")
                            .into_iter()
                            .map(|name| span(name.as_bytes())),
                    );
                    action = 2;
                }
                4 => joined.resize(n, 0),
                _ => panic!("invalid K membership operation"),
            }
        }
        panic!("too many K workspace requests")
    }
}

#[cfg(test)]
pub(super) fn lo_membership_contract() {
    let scope = Scope {
        root: "/r".into(),
        workspaces: vec![Workspace {
            manifest: "game/Cargo.toml".into(),
            members: BTreeMap::from([("game/a/Cargo.toml".into(), "a".into())]),
            targets: vec![],
        }],
    };
    let args = ["--manifest-path=game/Cargo.toml", "-pa"];
    assert!(scope.lo_membership(&args, relative_manifest, |p| Some(p.to_owned())));
    assert!(!scope.lo_membership(&args, relative_manifest, |_| None));
}
