fn sign_bundle(
    bundle: &Path,
    entitlements: &Path,
    run: impl FnOnce(&mut std::process::Command) -> std::io::Result<std::process::ExitStatus>,
) -> Result<(), exact_apple_stamp::StampError> {
    let mut bytes = vec![0; 128];
    let n = k::xcli_sign_action(0, &[], &mut bytes).unwrap();
    let mut r = Reader(&bytes[..usize::try_from(n).unwrap()]);
    assert_eq!(r.num(), 1);
    let mut command = std::process::Command::new(r.text());
    for _ in 0..r.num() {
        command.arg(r.text());
    }
    let paths = [bundle, entitlements];
    while !r.0.is_empty() {
        command.arg(paths[r.num()]);
    }
    let (reply, detail) = match run(&mut command) {
        Ok(status) if status.success() => (1, String::new()),
        Err(e) => (2, e.to_string()),
        Ok(status) => (3, status.to_string()),
    };
    bytes.resize(128 + detail.len(), 0);
    let n = k::xcli_sign_action(reply, detail.as_bytes(), &mut bytes).unwrap();
    let mut r = Reader(&bytes[..usize::try_from(n).unwrap()]);
    match r.num() {
        2 => Ok(()),
        3 | 4 => {
            let code = match r.text().as_str() {
                "stamp.signing" => "stamp.signing",
                _ => unreachable!(),
            };
            Err(exact_apple_stamp::StampError::new(code, r.text()))
        }
        _ => unreachable!(),
    }
}
