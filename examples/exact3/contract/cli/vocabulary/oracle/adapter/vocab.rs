// The caller lends initialized storage. K returns sizes on a short loan.
pub fn run(args: &[String]) -> std::process::ExitCode {
    let mut bytes = Vec::new();
    for arg in args {
        bytes.extend_from_slice(arg.as_bytes());
        bytes.push(0);
    }
    let (mut out, mut err, mut info) = (vec![0; 16384], vec![0; 1024], vec![0; 4 + args.len() * 2]);
    loop {
        let status = crate::vocab_k::ffi::cli_vocab_run(&bytes, &mut out, &mut err, &mut info)
            .expect("vocabulary trap");
        if status == -1 {
            out.resize(info[1] as usize, 0);
            err.resize(info[2] as usize, 0);
            continue;
        }
        assert_eq!(status, i64::from(info[1]));
        let (mut start, mut error_start) = (0, 0);
        let parts = info[4..].chunks_exact(2).take(info[3] as usize);
        for pair in parts.chain(std::iter::once(&info[1..3])) {
            let (end, error_end) = (pair[0] as usize, pair[1] as usize);
            if end > start {
                print!("{}", std::str::from_utf8(&out[start..end]).unwrap());
            }
            if error_end > error_start {
                eprint!(
                    "{}",
                    std::str::from_utf8(&err[error_start..error_end]).unwrap()
                );
            }
            (start, error_start) = (end, error_end);
        }
        return std::process::ExitCode::from(info[0] as u8);
    }
}
