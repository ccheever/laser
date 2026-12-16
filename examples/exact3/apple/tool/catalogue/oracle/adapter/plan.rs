pub(super) fn check_compiler_inputs(
    output: &str,
    workspace: &Path,
    build: &Path,
    covers: impl Fn(&Path) -> bool,
) -> Result<()> {
    use std::os::unix::ffi::OsStrExt;
    let root = workspace.as_os_str().as_bytes();
    let mut data = Vec::new();
    let mut cuts = vec![0u32];
    let mut size = output.len().max(root.len()).max(256);
    loop {
        let mut tape = vec![0; size];
        let mut canonical = vec![0; size];
        let mut file = vec![0; size];
        let mut package = vec![0; size];
        let mut source = vec![0; size];
        let mut decoded = vec![0; size];
        let mut record = vec![0; size];
        let mut path = vec![0; size];
        let mut scratch = vec![0; size];
        let mut reply = vec![0; size];
        let mut dst = vec![0; size];
        let code = crate::at_bridge::at_audit_plan(
            output.as_bytes(), root, &data, &cuts, &mut tape, &mut canonical,
            &mut file, &mut package, &mut source, &mut decoded, &mut record,
            &mut path, &mut scratch, &mut reply, &mut dst,
        ).expect("K compiler inputs");
        let bytes = &dst[..reply[0] as usize];
        match code {
            0 => {
                #[cfg(debug_assertions)]
                if std::env::var_os("EXACT_TEST_CATALOGUE_AUDIT").is_some() {
                    eprintln!("Apple compiler audit: {} records, {} explicit paths", reply[1], reply[2]);
                }
                let mut start = 0;
                for &end in &reply[3..3 + reply[2] as usize] {
                    check_path(Path::new(std::ffi::OsStr::from_bytes(&bytes[start..end as usize])), build, &covers)?;
                    start = end as usize;
                }
                return Ok(());
            }
            1 => {
                let input = Path::new(std::ffi::OsStr::from_bytes(bytes));
                data.extend_from_slice(read_record(input, build)?.as_bytes());
            }
            2 => {
                let input = Path::new(std::ffi::OsStr::from_bytes(bytes));
                if input.is_file() { data.push(1); }
            }
            3 => return Err(std::str::from_utf8(bytes).expect("K compiler diagnostic UTF-8").to_owned().into()),
            4 => {
                size = size.checked_mul(2).filter(|n| *n <= u32::MAX as usize)
                    .ok_or("compiler inputs exceed ABI capacity")?;
                continue;
            }
            _ => return Err("invalid compiler input observation".into()),
        }
        cuts.push(u32::try_from(data.len()).map_err(|_| "compiler observations exceed ABI capacity")?);
    }
}
