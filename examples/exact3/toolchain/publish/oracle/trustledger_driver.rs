impl TrustLedger {
    fn xtc_load(home: &File, name: &Path, trusted: &[u8; 32]) -> Result<Self> {
        let mut state = [0; 5];
        let (mut raw, mut floor) = (None, None);
        let mut reply = 0;
        loop {
            reply = match crate::xtc::xtc_trust_step(false, false, reply, &mut state).unwrap() {
                1 => match read_confined_optional(home, name, state[4].into(), "toolchain.ledger-invalid") {
                    Ok(Some(bytes)) => { raw = Some(bytes); 1 }
                    Ok(None) => 2,
                    Err(_) => 3,
                },
                2 => match verify_signer_floor(raw.as_deref().unwrap(), trusted) {
                    Ok(cp) => { floor = Some(cp); 1 }
                    Err(_) => 3,
                },
                9 => return Ok(match (state[1], state[2]) {
                    (0, 0) => Self { floor: None, raw: None },
                    (1, 2) => Self { floor, raw },
                    _ => unreachable!(),
                }),
                10 => return Err(refusal(
                    "toolchain.ledger-invalid",
                    "restore the signer trust floor from its trusted backup",
                )),
                _ => unreachable!("invalid trust load"),
            };
        }
    }

    fn xtc_commit(
        &mut self, path: &Path, home: &File, key: &Ed25519KeyPair,
        trusted: &[u8; 32], next: &OriginCheckpoint,
    ) -> Result<()> {
        let mut state = [0; 5];
        let (mut parent, mut bytes, mut stage) = (None, None, None);
        let (mut reply, mut failure) = (0, None);
        loop {
            let op = crate::xtc::xtc_trust_step(true, self.floor.is_some(), reply, &mut state).unwrap();
            let result = match op {
                3 => crate::xtc_publish::floor(self.floor.as_ref().unwrap(), next),
                4 => sign_signer_floor(next, key, trusted).map(|value| bytes = Some(value)),
                5 => path.parent().ok_or_else(|| io("signer trust floor needs a directory"))
                    .map(|dir| parent = Some(dir)),
                6 => staged_file(parent.unwrap(), bytes.as_deref().unwrap(), Permissions::from_mode(state[4]))
                    .map(|value| stage = Some(value)),
                7 => stage.take().unwrap().persist(path).map(|_| ()).map_err(io),
                8 => sync_after_replace(home, "the signer trust floor"),
                9 => {
                    assert_eq!((state[1], state[2]), (3, 4));
                    self.floor = Some(next.clone());
                    self.raw = bytes;
                    return Ok(());
                }
                11 => return Err(failure.unwrap()),
                _ => unreachable!("invalid trust commit"),
            };
            failure = result.err();
            reply = if failure.is_some() { 3 } else { 1 };
        }
    }
}
