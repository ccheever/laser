#[cfg(windows)]
mod win32;
fn main() -> Result<(), String> {
    let mut args = std::env::args_os().skip(1);
    let command =
        exact_windows::ffi::win_start(cfg!(windows), args.len() as u32, 0, false).unwrap();
    #[cfg(windows)]
    if command == 1 {
        let path = args.next().unwrap();
        let bytes = std::fs::read(&path);
        if exact_windows::ffi::win_start(true, 1, 1, bytes.is_err()).unwrap() == 7 {
            return Err(format!("cannot read {path:?}: {}", bytes.unwrap_err()));
        }
        let plan = exact_plan::Plan::decode(&bytes.unwrap());
        if exact_windows::ffi::win_start(true, 1, 2, plan.is_err()).unwrap() == 8 {
            return Err(format!(
                "rebuild {path:?} with contract build --target windows: {:?}",
                plan.err().unwrap()
            ));
        }
        return win32::run(plan.unwrap());
    }
    Err(exact_windows::message(command))
}
