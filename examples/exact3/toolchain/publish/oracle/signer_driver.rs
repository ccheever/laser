fn xtc_signer_file(kind: u32, name: &std::ffi::OsStr) -> OsString {
    use std::os::unix::ffi::{OsStrExt, OsStringExt};
    let mut buf = vec![0; name.len() + 8];
    let n = crate::xtc::xtc_signer_name(kind, name.as_bytes(), &mut buf).unwrap();
    buf.truncate(n.try_into().unwrap());
    OsString::from_vec(buf)
}

fn xtc_load_signer(key_dir: &Path, key: &Path) -> Result<Signer> {
    let mut state = [0; 7];
    let mut note = [0; 64];
    let mut directory = None;
    let mut signer: Option<Ed25519KeyPair> = None;
    let mut trusted = [0; 32];
    let mut bytes = Vec::new();
    let (mut path, mut records, mut trust_name) = (PathBuf::new(), PathBuf::new(), OsString::new());
    let (mut ledger, mut floor) = (None, None);
    let mut reply: Result<()> = Ok(());
    loop {
        let public = signer.as_ref().map_or(&[][..], |s| s.public_key().as_ref());
        let request = crate::xtc::xtc_signer_load(
            reply.is_ok(), public, &trusted, &mut state, &mut note,
        ).unwrap();
        let reason = std::str::from_utf8(&note[..(request >> 8) as usize]).unwrap();
        reply = match request & 255 {
            1 => File::open(key_dir).map(|d| directory = Some(d)).map_err(io),
            2 => directory.as_ref().unwrap().lock().map_err(io),
            3 => key.file_name().ok_or_else(|| io("")).map(|name| {
                path = key_dir.join(xtc_signer_file(0, name));
                records = key_dir.join(xtc_signer_file(1, name));
                trust_name = xtc_signer_file(2, name);
            }),
            4 => trusted_key().map(|k| trusted = k),
            5 => read(key, state[6].into(), "signing key", "toolchain.key-unavailable")
                .map(|raw| bytes = raw),
            6 => Ed25519KeyPair::from_pkcs8_maybe_unchecked(&bytes)
                .map(|k| signer = Some(k)).map_err(|_| io("")),
            7 => Ledger::load(&path, &trusted).map(|l| ledger = Some(l)),
            8 => TrustLedger::load(directory.as_ref().unwrap(), Path::new(&trust_name), &trusted)
                .map(|l| floor = Some(l)),
            9 => return Ok(Signer {
                directory: directory.unwrap(), path, records, trust_path: key_dir.join(trust_name),
                key: signer.unwrap(), trusted, ledger: ledger.unwrap(), trust_ledger: floor.unwrap(),
            }),
            10 => return Err(reply.unwrap_err()),
            11 => return Err(io(reason)),
            12 => return Err(refusal("toolchain.key-unavailable", reason)),
            13 => return Err(refusal("toolchain.key-mismatch", reason)),
            _ => unreachable!("invalid signer request {request}"),
        };
    }
}
