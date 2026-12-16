fn lo_workspace_record<T>(
    root: &Path,
    mut resolve: impl FnMut(&Path) -> std::io::Result<PathBuf>,
    mut load: impl FnMut(&[&str]) -> Result<T, String>,
) -> Result<Vec<T>, String> {
    use std::io::Write;
    use std::os::unix::ffi::OsStrExt;
    let mut trace = Vec::new();
    let mut commands = Vec::new();
    let mut current = 0;
    let mut successes = 0;
    let answer = lo_workspace_original(
        root,
        |p| {
            let result = resolve(p);
            let (error, retained) = match &result {
                Ok(path) => (0, path.as_os_str().as_bytes().to_vec()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => (2, Vec::new()),
                Err(e) => (1, e.to_string().into_bytes()),
            };
            trace.push((p.as_os_str().as_bytes().to_vec(), error, retained));
            result
        },
        |args| {
            let result = load(args);
            let pos = if args.last() == Some(&"game/Cargo.toml") {
                0
            } else {
                1
            };
            if result.is_ok() {
                successes |= 1 << pos;
            }
            commands.push((pos, args.join("\0"), result.as_ref().err().cloned()));
            current += 1;
            result
        },
    );
    let Some(path) = std::env::var_os("LOOP_WORKSPACE_OBSERVATIONS") else {
        return answer;
    };
    assert_eq!(current, commands.len());
    let line = serde_json::to_string(&(
        root.as_os_str().as_bytes(),
        trace,
        commands,
        successes,
        answer.as_ref().err(),
    ))
    .unwrap();
    let mut out = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)
        .unwrap();
    writeln!(out, "{line}").unwrap();
    answer
}

#[test]
fn lo_workspace_cases() {
    use std::os::unix::ffi::OsStrExt;
    let roots: &[&[u8]] = &[b"/", b"/checkout", b"/root/\xff", "/a/é".as_bytes()];
    for a in 0..=17 {
        for b in 0..=17 {
            let root = Path::new(std::ffi::OsStr::from_bytes(roots[(a + b) % roots.len()]));
            let mut next = [a, b].into_iter();
            let _ = lo_workspace_record(
                root,
                |p| lo_workspace_resolution(p, next.next().unwrap()),
                |args| {
                    let kind = if args[8] == "game/Cargo.toml" { a } else { b };
                    lo_workspace_load(kind)
                },
            );
        }
    }
}
