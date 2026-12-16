pub(crate) fn compile_in(
    sources: &[String],
    target: MetalTarget,
    math_mode: MetalMathMode,
    env: Env,
) -> Result<(MetalAbi, Vec<Vec<u8>>), String> {
    let mut abi = None;
    let loaded = compile_to(sources, target, math_mode, env, Some(&mut abi))?;
    Ok((abi.expect("requested Metal metadata"), loaded))
}

pub(crate) fn compile_to(
    sources: &[String],
    target: MetalTarget,
    math_mode: MetalMathMode,
    env: Env,
    mut metadata: Option<&mut Option<MetalAbi>>,
) -> Result<Vec<Vec<u8>>, String> {
    use crate::ffi::*;
    let mut job = [0; 4];
    let mut dir = PathBuf::new();
    let count = u32::try_from(sources.len()).unwrap();
    let mut packet = vec![0; (256 + sources.len() * 24).min(u32::MAX as usize)];
    let mut compiler_version = String::new();
    let mut pending = crate::storage::host::Session::new(count.max(1)).unwrap();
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
                .map_err(|e| e.to_string())
                .and_then(|bytes| {
                    pending.create(i).unwrap();
                    for block in bytes.chunks(1 << 20) {
                        if !pending.gb_save(i, i, block, false, u32::MAX).unwrap() {
                            return Err("library exceeds K storage".into());
                        }
                    }
                    assert!(pending.gb_save(i, i, &[], true, u32::MAX).unwrap());
                    Ok(())
                }),
            7 => {
                let _ = fs::remove_dir_all(&dir);
                Ok(())
            }
            8 => {
                let mut libraries = Vec::with_capacity(count as usize);
                loop {
                    match gb_project(&mut job, count, metadata.is_some()).unwrap() {
                        1 => {
                            let id = job[1];
                            let len = pending.gb_size(id, count).unwrap();
                            assert_ne!(len, u64::MAX);
                            let mut data = vec![0; len as usize];
                            for (j, block) in data.chunks_mut(1 << 20).enumerate() {
                                assert!(
                                    pending.gb_load(id, count, (j << 20) as u32, block).unwrap()
                                );
                            }
                            libraries.push(data);
                            pending.destroy(id).unwrap();
                        }
                        2 => {
                            let mut abi = [0; 64];
                            let n = gb_metal_abi(&mut abi).unwrap();
                            let (policy, translator) = std::str::from_utf8(&abi[7..n as usize])
                                .unwrap()
                                .split_once('\0')
                                .unwrap();
                            **metadata.as_mut().unwrap() = Some(MetalAbi {
                                manifest_version: u32::from_le_bytes(abi[..4].try_into().unwrap()),
                                target,
                                min_os: request(),
                                msl_version: (abi[4], abi[5]),
                                math_mode,
                                preserve_invariance: abi[6] != 0,
                                bounds_check_policy: policy.into(),
                                translator_version: translator.into(),
                                compiler_version: std::mem::take(&mut compiler_version),
                            });
                        }
                        3 => return Ok(libraries),
                        _ => unreachable!(),
                    }
                }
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
