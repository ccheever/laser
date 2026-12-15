impl Scope {
    fn lo_record_workspace(
        &self,
        args: &[&str],
        resolve: impl FnOnce(&Path) -> Option<PathBuf>,
    ) -> bool {
        use std::io::Write;
        use std::os::unix::ffi::OsStrExt;
        let mut requested = None;
        let mut normalized = None;
        let mut joined = None;
        let mut canonical = None;
        let result = self.lo_stock_workspace(
            args,
            |word| {
                requested = Some(word.to_string());
                normalized = relative_manifest(word);
                normalized.clone()
            },
            |path| {
                joined = Some(path.as_os_str().as_bytes().to_vec());
                canonical = resolve(path);
                canonical.clone()
            },
        );
        if let Some(path) = std::env::var_os("LOOP_MEMBERSHIP_OBSERVATIONS") {
            let count = option_values(args, "--manifest-path", "--manifest-path").len();
            let packages = option_values(args, "--package", "-p");
            let root = self.root.as_os_str().as_bytes();
            let answer = canonical.as_ref().map(|p| p.as_os_str().as_bytes());
            let workspaces = self
                .workspaces
                .iter()
                .map(|w| (&w.manifest, w.members.iter().collect::<Vec<_>>()))
                .collect::<Vec<_>>();
            let row = (
                root, count, requested, normalized, joined, answer, workspaces, packages, result,
            );
            let mut f = std::fs::OpenOptions::new()
                .append(true)
                .create(true)
                .open(path)
                .unwrap();
            writeln!(f, "{}", serde_json::to_string(&row).unwrap()).unwrap();
        }
        result
    }
}

#[test]
fn lo_membership_cases() {
    for (scope, args, resolved) in lo_workspace_samples() {
        let words = args.iter().map(String::as_str).collect::<Vec<_>>();
        scope.lo_record_workspace(&words, |_| resolved);
    }
}
