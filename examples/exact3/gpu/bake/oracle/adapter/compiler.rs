pub(crate) fn compile_in(
    sources: &[String],
    target: MetalTarget,
    math_mode: MetalMathMode,
    env: Env,
) -> Result<(MetalAbi, Vec<Vec<u8>>), String> {
    use crate::ffi::*;
    let mut job = [0; 4];
    let mut dir = PathBuf::new();
    let count = u32::try_from(sources.len()).unwrap();
    let mut packet = vec![0; 256 + sources.len() * 24];
    let mut compiler_version = String::new();
    let mut libraries = Vec::new();
    let mut error = String::new();
    let mut status = 0;
    loop {
        let op = gb_compile(&mut job, count, status).unwrap();
        status = 0;
        let i = job[1];
        let mut request = || {
            let n = gb_command(op, target as u32, math_mode as u32, i, count, &mut packet).unwrap();
            String::from_utf8(packet[..n as usize].to_vec()).unwrap()
        };
        let result = match op {
            1 => {
                let mut name = [0; 64];
                let n = gb_temp(std::process::id(), job[2], true, &mut name).unwrap();
                dir = std::env::temp_dir().join(std::str::from_utf8(&name[..n as usize]).unwrap());
                match fs::create_dir(&dir) {
                    Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                        status = 2;
                        error = e.to_string();
                        continue;
                    }
                    r => r.map_err(|e| e.to_string()),
                }
            }
            2 | 4 | 5 => {
                let command = request();
                let (sdk, args) = command.split_once('\0').unwrap();
                xcrun(&dir, sdk, &args.split('\0').collect::<Vec<_>>(), env).and_then(|text| {
                    if op == 2 {
                        let n = gb_version(text.as_bytes()).unwrap();
                        compiler_version = text
                            .get(..n as usize)
                            .ok_or("missing Metal compiler version")?
                            .into();
                    }
                    Ok(())
                })
            }
            3 => fs::write(dir.join(request()), &sources[i as usize]).map_err(|e| e.to_string()),
            6 => fs::read(dir.join(request()))
                .map(|b| libraries.push(b))
                .map_err(|e| e.to_string()),
            7 => {
                let _ = fs::remove_dir_all(&dir);
                Ok(())
            }
            8 => {
                return Ok((
                    MetalAbi {
                        manifest_version: MANIFEST_VERSION,
                        target,
                        min_os: request(),
                        msl_version: MSL_VERSION,
                        math_mode,
                        preserve_invariance: true,
                        bounds_check_policy: "restrict".into(),
                        translator_version: TRANSLATOR.into(),
                        compiler_version,
                    },
                    libraries,
                ));
            }
            9 => return Err(error),
            _ => unreachable!(),
        };
        if let Err(e) = result {
            status = 1;
            error = e;
        }
    }
}
