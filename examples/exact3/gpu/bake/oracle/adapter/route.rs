pub(crate) const ROUTE: Env = &|key| {
    crate::ffi::gb_env(cfg!(target_env = "sim"))
        .unwrap()
        .then(|| std::env::var_os(key))
        .flatten()
};

fn xcrun(dir: &Path, sdk: &str, args: &[&str], env: Env) -> Result<String, String> {
    let mut previous = 0;
    let mut found = false;
    let mut tools = None;
    let mut root = None;
    let mut dst = [0; 256];
    let mut command = loop {
        let code = crate::ffi::gb_route(previous, found, sdk.as_bytes(), &mut dst).unwrap();
        let text = std::str::from_utf8(&dst[..code as u32 as usize]).unwrap();
        previous = (code >> 32) as u32;
        match previous {
            1 => {
                tools = env(text);
                found = tools.is_some();
            }
            2 => {
                root = env(text);
                found = root.is_some();
            }
            3 => {
                let (tool, flag) = text.split_once('\0').unwrap();
                let mut cmd = Command::new(tool);
                cmd.args([flag, sdk]).args(args);
                break cmd;
            }
            4 => {
                let (tool, rest) = args.split_first().ok_or("a Metal tool to run")?;
                let mut cmd = Command::new(Path::new(&tools.unwrap()).join(tool));
                cmd.args(rest).env(text, root.unwrap());
                break cmd;
            }
            5 => return Err(text.into()),
            _ => unreachable!(),
        }
    };
    let (mode, status, bytes) = match command.current_dir(dir).output() {
        Ok(o) if o.status.success() => (0, String::new(), o.stdout),
        Ok(o) => (2, o.status.to_string(), o.stderr),
        Err(e) => (1, e.to_string(), Vec::new()),
    };
    let args = args.join("\0");
    let mut dst = vec![0; (64 + sdk.len() + 4 * args.len() + status.len() + 3 * bytes.len()).min(u32::MAX as usize)];
    let n = crate::ffi::gb_output(
        mode,
        sdk.as_bytes(),
        args.as_bytes(),
        status.as_bytes(),
        &bytes,
        &mut dst,
    )
    .unwrap();
    assert_ne!(n, u32::MAX);
    dst.truncate(n as usize);
    let text = String::from_utf8(dst).unwrap();
    if mode == 0 { Ok(text) } else { Err(text) }
}
