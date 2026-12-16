pub fn copy_app(from: &Path, to: &Path) -> io::Result<()> {
    let mut state = k::SesLaunchWalk {
        op: 1,
        ..Default::default()
    };
    let mut dirs: Vec<(std::fs::ReadDir, PathBuf)> = Vec::new();
    let (mut src, mut dst) = (from.to_owned(), to.to_owned());
    let mut error = None;
    while state.op != 0 {
        let observed = (|| -> io::Result<u32> {
            match state.op {
                1 => std::fs::create_dir_all(&dst)?,
                2 => dirs.push((std::fs::read_dir(&src)?, std::mem::take(&mut dst))),
                3 => {
                    let (it, root) = &mut dirs[state.depth as usize - 1];
                    if let Some(entry) = it.next() {
                        src = entry?.path();
                        let name = src.file_name().unwrap_or_default();
                        dst = root.join(name);
                        let raw = name.as_encoded_bytes();
                        return Ok(
                            1 + k::ses_launch_copy(src.is_dir(), &raw[..raw.len().min(7)]).unwrap(),
                        );
                    }
                }
                4 => drop(std::fs::copy(&src, &dst)?),
                5 => drop(dirs.pop().unwrap()),
                _ => unreachable!(),
            }
            Ok(0)
        })();
        let event = observed.unwrap_or_else(|e| {
            error = Some(e);
            4
        });
        assert!(k::ses_launch_walk(&mut state, event).unwrap());
    }
    if state.failed == 0 {
        Ok(())
    } else {
        Err(error.unwrap())
    }
}
