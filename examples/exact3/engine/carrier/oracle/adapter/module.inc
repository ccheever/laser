pub fn drawing_module(app: &Path) -> Result<(PathBuf, String, String), String> {
    let mut data = app.join("data");
    let mut text = String::new();
    let mut name = None;
    let mut unit = Err(String::new());
    let mut error = String::new();
    let mut state = 0;
    let mut ok = true;
    loop {
        state = ffi::ec_module(state, ok).unwrap();
        ok = match state {
            1 => match data.canonicalize() {
                Ok(path) => {
                    data = path;
                    true
                }
                Err(e) => {
                    error = e.to_string();
                    false
                }
            },
            2 | 4 => match std::fs::read_to_string(data.join(if state == 2 {
                "Cargo.toml"
            } else {
                "src/lib.rs"
            })) {
                Ok(s) => {
                    text = s;
                    true
                }
                Err(e) => {
                    error = e.to_string();
                    text.clear();
                    false
                }
            },
            3 => {
                name = package(&text);
                name.is_some()
            }
            5 => {
                unit = source(&text);
                unit.is_ok()
            }
            6 => return Ok((data, name.unwrap(), unit.unwrap())),
            7 => {
                return Err(format!(
                    "{}: {error}; {FIX}",
                    data.join("Cargo.toml").display()
                ))
            }
            8 => return Err(format!("data/Cargo.toml names no package; {FIX}")),
            9 => return Err(unit.unwrap_err()),
            _ => unreachable!(),
        }
    }
}
fn input_name(i: u32) -> String {
    let mut dst = vec![0; 32];
    let n = ffi::ec_file(i, &mut dst).unwrap();
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}
fn cargo_build(drawing: bool, dir: &Path, target: &Path) -> Result<std::process::Output, String> {
    let mut cargo = None;
    for i in 0.. {
        let mut buf = [0; 128];
        let n = ffi::ec_command(i, drawing, &mut buf).unwrap();
        if i == 0 {
            cargo = Some(Command::new(
                std::str::from_utf8(&buf[..n as usize]).unwrap(),
            ));
            continue;
        }
        let cmd = cargo.as_mut().unwrap();
        match n {
            0 => break,
            1 => cmd.arg(dir.join(input_name(0))),
            2 => cmd.arg(target),
            3 => cmd.env_remove("CARGO_TARGET_DIR"),
            4 => cmd.env_remove("RUSTUP_TOOLCHAIN"),
            len => cmd.arg(std::str::from_utf8(&buf[..len as usize]).unwrap()),
        };
    }
    cargo
        .unwrap()
        .output()
        .map_err(|e| format!("cargo did not run: {e}"))
}
