use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;

// Paths and executable names are raw OS bytes. The command loan is
// complete before the child starts, so a short buffer cannot run it twice.
fn process(bytes: &[u8]) -> Command {
    let mut words = bytes.strip_suffix(&[0]).unwrap().split(|&b| b == 0).map(OsStr::from_bytes);
    let cwd = words.next().unwrap();
    let mut cmd = Command::new(words.next().unwrap());
    cmd.current_dir(cwd).args(words);
    cmd
}

fn request(args: &[String], root: &Path, canonical: &Path, error: &str, log: &[i64])
    -> ([u32;10],Vec<u8>) {
    let packed: Vec<u8> = args.iter().flat_map(|a| a.bytes().chain([0])).collect();
    let cargo = std::env::var_os("CARGO");
    let mut meta = [0; 10];
    let mut dst = vec![0; 1024];
    loop {
        let n = crate::k_verify::cli_verify_run(
            &packed, root.as_os_str().as_bytes(), cargo.as_deref().unwrap_or_default().as_bytes(),
            canonical.as_os_str().as_bytes(), error.as_bytes(), cargo.is_some(), 1, 1, log,
            &mut meta, &mut dst).unwrap();
        if n != -1 {
            assert!(n >= 0 && meta[7] as i64 == n);
            dst.truncate(n as usize);
            return (meta,dst);
        }
        let larger = dst.len().saturating_mul(2).min(u32::MAX as usize);
        assert!(larger > dst.len());
        dst.resize(larger, 0);
    }
}

pub fn run(args: &[String]) -> ExitCode {
    let mut canonical = std::path::PathBuf::new();
    let mut error = String::new();
    let mut log = Vec::new();
    loop {
        let (ticket,bytes) = request(args,contract::root::sdk_root(),&canonical,&error,&log);
        let path = Path::new(OsStr::from_bytes(&bytes));
        let result = match ticket[3] {
            0 => {
                match ticket[4] {
                    1 => print!("{}",std::str::from_utf8(&bytes).unwrap()),
                    2 => eprint!("{}",std::str::from_utf8(&bytes).unwrap()),
                    0 => {}
                    _ => unreachable!(),
                }
                return ExitCode::from(ticket[9] as u8);
            }
            21 => path.canonicalize().map(|p| { canonical=p; 0 }),
            22 => Ok(if path.is_file() {0} else {-1}),
            23 => process(&bytes).status().map(|s| s.code().map(i64::from).unwrap_or(-2)),
            _ => unreachable!(),
        };
        let (status,errno) = match result {
            Ok(code) => (code,0),
            Err(e) => {
                error=e.to_string();
                (-1, e.raw_os_error().unwrap_or(0))
            }
        };
        log.extend(ticket[..3].iter().map(|&n| i64::from(n)));
        log.extend([status,i64::from(errno)]);
    }
}

#[cfg(test)]
fn difftest_command(root: &Path, file: &Path, rest: &[String]) -> Command {
    let mut args = vec!["app.contract".to_owned()];
    args.extend_from_slice(rest);
    let (meta,bytes) = request(&args,root,file,"",&[1,1,0,0,0,1,1,1,0,0]);
    assert_eq!(meta[3],23);
    process(&bytes)
}
