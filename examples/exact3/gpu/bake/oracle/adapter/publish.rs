fn write_manifest(
    path: &Path,
    write: impl FnOnce(&mut fs::File) -> io::Result<()>,
) -> io::Result<()> {
    let mut job = [0; 3];
    let mut file = None;
    let mut temporary = path.to_owned();
    let mut write = Some(write);
    let mut error = None;
    let mut completion = 0;
    loop {
        let op = crate::ffi::gb_publish(&mut job, completion).unwrap();
        completion = 0;
        let result = match op {
            1 => {
                let mut name = [0; 64];
                let n = crate::ffi::gb_temp(std::process::id(), job[1], false, &mut name).unwrap();
                temporary = path.with_file_name(std::str::from_utf8(&name[..n as usize]).unwrap());
                if temporary == path {
                    completion = 3;
                    continue;
                }
                fs::File::create_new(&temporary).map(|f| file = Some(f))
            }
            2 => write.take().unwrap()(file.as_mut().unwrap()),
            3 => file.as_ref().unwrap().sync_all(),
            4 => { drop(file.take()); Ok(()) }
            5 => fs::rename(&temporary, path),
            6 => fs::remove_file(&temporary),
            7 => return Ok(()),
            8 => return Err(error.unwrap()),
            _ => unreachable!(),
        };
        if let Err(e) = result {
            completion = if e.kind() == io::ErrorKind::AlreadyExists { 2 } else { 1 };
            if op != 1 || completion != 2 { error.get_or_insert(e); }
        }
    }
}
