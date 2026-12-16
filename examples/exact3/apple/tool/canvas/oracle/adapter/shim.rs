fn canvas_request(key: u32) -> String {
    canvas_bytes(|dst| crate::ffi::at_canvas_request(key, dst))
}
fn canvas_program(mode: u32) -> Vec<u8> {
    canvas_bytes(|dst| crate::ffi::at_canvas_program(mode, dst)).into_bytes()
}
fn write_shim(app: &Path, out: &Path, kind: ResidentKind, has_undrawn: bool) -> Result<PathBuf> {
    let workspace = root();
    let mut module = None;
    let mut patches = String::new();
    let mut shim = PathBuf::new();
    let mut manifest = String::new();
    let mut link = String::new();
    let io = |e: std::io::Error| e.to_string();
    for op in canvas_program(0) {
        match op {
            1 => module = Some(exact_engine_carrier::drawing_module(app)?),
            2 => {
                patches = exact_engine_carrier::patches(
                    &fs::read_to_string(workspace.join(canvas_request(1))).map_err(io)?,
                    &workspace,
                )?
            }
            3 => {
                shim = out.join(canvas_request(2));
                fs::create_dir_all(&shim).map_err(io)?;
            }
            4 => {
                let (data, package, source) = module.as_ref().unwrap();
                let dep = |key| workspace.join(canvas_request(key));
                manifest = canvas_bytes(|dst| {
                    crate::ffi::at_canvas_shim(
                        data.as_os_str().as_encoded_bytes(),
                        package.as_bytes(),
                        dep(3).as_os_str().as_encoded_bytes(),
                        dep(4).as_os_str().as_encoded_bytes(),
                        dep(5).as_os_str().as_encoded_bytes(),
                        patches.as_bytes(),
                        kind.calls(),
                        dst,
                    )
                });
                link = canvas_bytes(|dst| {
                    crate::ffi::at_canvas_link(source.as_bytes(), has_undrawn, dst)
                });
            }
            5 => fs::write(shim.join(canvas_request(1)), &manifest).map_err(io)?,
            6 => {
                fs::copy(
                    workspace.join(canvas_request(6)),
                    shim.join(canvas_request(6)),
                )
                .map_err(io)?;
            }
            7 => fs::write(shim.join(canvas_request(7)), &link).map_err(io)?,
            8 => return Ok(shim.join(canvas_request(1)).canonicalize().map_err(io)?),
            _ => unreachable!(),
        }
    }
    unreachable!()
}
