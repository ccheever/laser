use crate::parse::Reader;

pub(super) fn read(cwd: &Path, reader: impl std::io::Read) -> Result<CompileSession, String> {
    let json = super::read_bounded_stdin(reader, super::MAX_CHECK_STDIN_BYTES)
        .map_err(|error| format!("Cannot read Contract buffers: {error}"))?;
    let mut tmp = vec![0; json.len()];
    let mut dst = vec![0; json.len() + 128];
    let n = loop {
        match k::xcli_check_buffers(json.as_bytes(), &mut tmp, &mut dst).unwrap() {
            -1 => dst.resize(dst.len() * 2, 0),
            n => break usize::try_from(n).unwrap(),
        }
    };
    // Alternate serde representations and exact parse errors remain
    // available on rejected documents. Accepted sets use K directly.
    let mut table = Overlays::default();
    if n == 0 {
        let set: BufferSet = serde_json::from_str(&json)
            .map_err(|error| format!("Invalid Contract buffer set: {error}"))?;
        for b in set.buffers {
            install(&mut table, cwd, &b.path, b.source)?;
        }
    } else {
        let mut r = Reader(&dst[..n]);
        for _ in 0..r.num() {
            let name = r.text();
            install(&mut table, cwd, Path::new(&name), r.text())?;
        }
        assert!(r.0.is_empty());
    }
    let mut session = CompileSession::new();
    session.set_contract_overlays(table.pairs());
    Ok(session)
}

fn install(table: &mut Overlays, cwd: &Path, written: &Path, source: String) -> Result<(), String> {
    let cwd = cwd.as_os_str().as_bytes();
    let path = written.as_os_str().as_bytes();
    let size = 3 * (cwd.len() + written.as_os_str().as_bytes().len() + 1) + 128;
    let mut tmp = vec![0; size];
    let mut dst = vec![0; size];
    let n = k::xcli_check_overlay(cwd, path, 0, &mut tmp, &mut dst).unwrap();
    let mut r = Reader(&dst[..usize::try_from(n).unwrap()]);
    let path = match r.num() {
        0 => return Err(r.text()),
        1 => PathBuf::from(OsStr::from_bytes(r.0)),
        _ => unreachable!(),
    };
    let key = keys::contract_key(&path);
    let n = k::xcli_session_buffer(
        &table.store,
        &table.rows,
        &table.bytes,
        path.as_os_str().as_bytes(),
        key.as_os_str().as_bytes(),
        &mut tmp,
        &mut dst,
    )
    .unwrap();
    let mut r = Reader(&dst[..usize::try_from(n).unwrap()]);
    match r.num() {
        0 => Err(r.text()),
        2 => {
            table.put(&path, &key, &source);
            Ok(())
        }
        _ => unreachable!(),
    }
}
