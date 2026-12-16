#[cfg(windows)]
use exact_windows::ffi;
#[cfg(windows)]
mod win32;

#[cfg(windows)]
fn problem(code: u32, path: &std::ffi::OsStr, detail: String) -> String {
    let path = format!("{path:?}");
    let mut dst = vec![0; path.len() + detail.len() + 64];
    let len = exact_windows::ffi::win_problem(code, path.as_bytes(), detail.as_bytes(), &mut dst)
        .unwrap();
    dst.truncate(len as usize);
    String::from_utf8(dst).unwrap()
}

fn main() -> Result<(), String> {
    use exact_windows::ffi::win_start;
    let args = std::env::args_os().skip(1);
    let argc = u32::try_from(args.len()).map_err(|_| exact_windows::message(6))?;
    let command = win_start(cfg!(windows), argc, 0, false).unwrap();
    #[cfg(windows)]
    if command == 1 {
        let path = args.into_iter().next().unwrap();
        let bytes = std::fs::read(&path);
        let command = win_start(true, 1, 1, bytes.is_err()).unwrap();
        if command == 7 {
            return Err(problem(command, &path, bytes.unwrap_err().to_string()));
        }
        let bytes = bytes.unwrap();
        let plan = exact_plan::Plan::decode(&bytes);
        let command = win_start(true, 1, 2, plan.is_err()).unwrap();
        if command == 8 {
            return Err(problem(
                command,
                &path,
                format!("{:?}", plan.err().unwrap()),
            ));
        }
        let result = win32::run(plan.unwrap());
        return match win_start(true, 1, 3, result.is_err()).unwrap() {
            4 => Ok(()),
            9 => Err(result.unwrap_err()),
            _ => unreachable!(),
        };
    }
    Err(exact_windows::message(command))
}
