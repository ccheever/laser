fn cargo_args(
    command: &[&str],
    target: &str,
    target_dir: &Path,
    manifest: &Path,
    flags: &str,
) -> Result<Vec<String>> {
    let command = command.join("\0");
    let data = canvas_bytes(|dst| {
        crate::ffi::at_canvas_args(
            command.as_bytes(),
            target.as_bytes(),
            target_dir.as_os_str().as_encoded_bytes(),
            manifest.as_os_str().as_encoded_bytes(),
            flags.as_bytes(),
            dst,
        )
    });
    match data.as_bytes()[0] {
        b'+' => Ok(arguments(data[1..].to_owned())),
        b'!' => Err(data[1..].to_owned().into()),
        _ => panic!("missing Canvas argument status"),
    }
}
