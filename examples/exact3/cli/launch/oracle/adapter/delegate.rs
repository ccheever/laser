use exact_cli::launch_abi as k;
use std::os::unix::ffi::OsStrExt;
use std::{
    env,
    path::PathBuf,
    process::{exit, Command},
};

fn text(tui: bool, part: u32, path: &[u8], error: &str) -> String {
    let mut dst = vec![0; 256 + 3 * path.len() + error.len()];
    let n = k::xcli_delegate_text(tui, part, path, error.as_bytes(), &mut dst).unwrap();
    assert!(n as usize <= dst.len());
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}
pub fn run(tui: bool) {
    let args: Vec<_> = env::args().skip(2).collect();
    let first = args.first().map_or(&[][..], |s| s.as_bytes());
    let get = |part| text(tui, part, &[], "");
    let mut state = [0; 4];
    let mut op = 0;
    let mut reply = 0;
    let mut status = 0;
    let mut bin = PathBuf::new();
    let mut error = String::new();
    loop {
        op = k::xcli_launch_step(
            tui,
            args.len().try_into().unwrap(),
            first,
            op,
            reply,
            status,
            &mut state,
        )
        .unwrap();
        match op {
            1..=5 => {
                let path = match op {
                    1 => env::var(get(1)).ok().map(PathBuf::from),
                    2 => env::current_exe()
                        .ok()
                        .and_then(|p| p.parent().map(|d| d.join(get(0)))),
                    _ => Some(PathBuf::from(get(op)).join(get(0))),
                };
                reply = 2;
                if let Some(path) = path {
                    if path.is_file() {
                        bin = path;
                        reply = 1;
                    }
                }
            }
            6 => {
                if state[2] == 0 {
                    bin = PathBuf::from(get(0))
                }
                let mut command = Command::new(&bin);
                match state[1] {
                    0 => command.args(&args),
                    1 => command.arg(get(10)).args(&args),
                    2 => command.arg(get(10)).arg(get(11)),
                    _ => unreachable!(),
                };
                match command.status() {
                    Ok(s) => match s.code() {
                        Some(n) => {
                            status = n as u32;
                            reply = 1
                        }
                        None => reply = 2,
                    },
                    Err(e) => {
                        error = e.to_string();
                        reply = 3
                    }
                }
            }
            7 | 8 | 9 => {
                if op != 9 {
                    eprint!("{}", text(tui, op, bin.as_os_str().as_bytes(), &error))
                }
                exit(state[3] as i32)
            }
            _ => unreachable!(),
        }
    }
}
