// The caller lends initialized storage. K returns sizes on a short loan.
pub fn run(args: &[String]) -> std::process::ExitCode {
    let mut bytes = Vec::new();
    for arg in args {
        bytes.extend_from_slice(arg.as_bytes());
        bytes.push(0);
    }
    let (mut out, mut err, mut info) = (vec![0; 16384], vec![0; 1024], [0; 3]);
    loop {
        let status = crate::vocab_k::ffi::cli_vocab_run(&bytes, &mut out, &mut err, &mut info)
            .expect("vocabulary trap");
        if status == -1 {
            out.resize(info[1] as usize, 0);
            err.resize(info[2] as usize, 0);
            continue;
        }
        assert_eq!(status, i64::from(info[1]));
        if info[1] != 0 {
            print!("{}", std::str::from_utf8(&out[..info[1] as usize]).unwrap());
        }
        if info[2] != 0 {
            eprint!("{}", std::str::from_utf8(&err[..info[2] as usize]).unwrap());
        }
        return std::process::ExitCode::from(info[0] as u8);
    }
}
