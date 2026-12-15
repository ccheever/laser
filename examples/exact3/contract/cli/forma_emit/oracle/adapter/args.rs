pub fn args(
    parse: fn(&[u8], &mut [u32]) -> Result<u32, ffi::LaserError>,
    args: &[String],
    usage: &str,
) -> Result<[Option<String>; 4], std::process::ExitCode> {
    let data = packet(0, 0, &args.iter().map(String::as_str).collect::<Vec<_>>());
    let mut ids = [u32::MAX; 4];
    match parse(&data, &mut ids).unwrap() {
        0 => Ok(ids.map(|id| args.get(id as usize).cloned())),
        1 => {
            println!("{usage}");
            Err(std::process::ExitCode::SUCCESS)
        }
        _ => {
            eprintln!("{usage}");
            Err(std::process::ExitCode::from(2))
        }
    }
}
