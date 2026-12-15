fn xtc_anchor(anchor: &Path, now: u64) -> Result<TrustState> {
    let mut job = [0; 5];
    let mut app = None;
    let mut state = None;
    let mut resolved = None;
    let mut bytes = None;
    let mut root = None;
    let mut held = None;
    let mut verification = None;
    let mut op = crate::xtc::xtc_catalog_anchor(0, 0, 0, now, &mut job).unwrap();
    loop {
        let mut status = 0;
        let mut time = 0;
        match op {
            0 => {
                let code = "toolchain.trust-refused";
                return match job[2]{
                    1=>Err(refuse(code,format!("trust anchor `{}` is missing; enroll a trust root or pass --trust-root",anchor.display()))),
                    2=>Err(refuse(code,format!("trust anchor `{}` must not be a symlink",anchor.display()))),
                    3=>Err(held.unwrap()),
                    4=>Err(refuse(code,format!("no enrolled trust state in `{}`; use an enrolled app directory or pass --trust-root",anchor.display()))),
                    5=>Err(refuse(code,format!("cannot resolve trust root `{}`",anchor.display()))),
                    6=>Err(refuse(code,format!("trust root failed verification: {}",verification.unwrap()))),
                    7=>Ok(state.unwrap()),
                    8=>{
                        let root_meta:RootMetadata=root.unwrap();
                        Ok(TrustState{domain:root_meta.domain,channel:root_meta.channel,root_version:root_meta.version,root_bytes:bytes.unwrap(),
                            timestamp_seq_floor:0,timestamp_sha256:None,timestamp_floor_keys:None,targets_seq_floor:0,targets_sha256:[0;32],time_floor:job[4]})
                    }
                    _=>unreachable!()
                };
            }
            1 => {
                status = match std::fs::symlink_metadata(anchor) {
                    Err(_) => 1,
                    Ok(meta) if meta.file_type().is_symlink() => 2,
                    Ok(meta) if meta.is_dir() => 3,
                    Ok(_) => 0,
                }
            }
            2 => match crate::local::open_app_dir(anchor) {
                Ok(dir) => app = Some(dir),
                Err(e) => held = Some(e),
            },
            3 => match crate::trust_state::load_state(app.as_ref().unwrap()) {
                Ok(Some(s)) => state = Some(s),
                Ok(None) => status = 2,
                Err(e) => held = Some(e),
            },
            4 => match anchor.canonicalize() {
                Ok(path) => resolved = Some(path),
                Err(_) => status = 1,
            },
            5 => match read_initial_root(resolved.as_ref().unwrap()) {
                Ok(b) => bytes = Some(b),
                Err(e) => held = Some(e),
            },
            6 => match verify_root_self_signature(
                bytes.as_deref().unwrap(),
                Some(now),
                &RingEd25519Verifier,
                VerifierPolicy::default(),
            ) {
                Ok(meta) => {
                    time = meta.issued_at;
                    root = Some(meta);
                }
                Err(e) => {
                    verification = Some(e);
                    status = 1;
                }
            },
            _ => unreachable!(),
        }
        if held.is_some() {
            status = 1;
        }
        op = crate::xtc::xtc_catalog_anchor(1, job[1] as u32, status, time, &mut job).unwrap();
    }
}
