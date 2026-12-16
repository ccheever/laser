pub(super) fn product_archive(output: &str, manifest: &Path) -> Result<PathBuf> {
    let mut scratch = vec![0;output.len()];
    let data = canvas_bytes(|dst|crate::ffi::at_canvas_archive(output.as_bytes(),
        manifest.as_os_str().as_encoded_bytes(),&mut scratch,dst));
    match data.as_bytes()[0] {
        b'+' => Ok(PathBuf::from(&data[1..])),
        b'!' => Err(data[1..].to_owned().into()),
        _ => panic!("missing Canvas archive status"),
    }
}
