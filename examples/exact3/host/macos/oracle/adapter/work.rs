fn compiler_work_dir(output: &Path) -> Result<PathBuf, String> {
    use crate::adapter::k;
    let mut name = [0; 16];
    let len = k::mac_work(0, false, &[], &[], &mut name).unwrap() as usize;
    assert!(len > 0);
    let work = output.join(std::str::from_utf8(&name[..len]).unwrap());
    let complete = |stage, result: std::io::Result<PathBuf>| {
        let display = work.to_string_lossy();
        let detail = result.as_ref().err().map(ToString::to_string).unwrap_or_default();
        let bytes = result.as_ref().map_or(display.as_bytes(), |p| p.as_os_str().as_encoded_bytes());
        let mut msg = vec![0; bytes.len() + detail.len() + 64];
        let reply = k::mac_work(stage, result.is_err(), bytes, detail.as_bytes(), &mut msg).unwrap();
        match reply {
            1 | 2 => { assert_eq!(reply, u64::from(stage)); Ok(result.unwrap()) }
            n if n >= 3 => Err(String::from_utf8(msg[..n as usize - 3].to_vec()).unwrap()),
            _ => panic!("invalid work directory request"),
        }
    };
    complete(1, fs::create_dir_all(&work).map(|_| work.clone()))?;
    complete(2, work.canonicalize())
}

