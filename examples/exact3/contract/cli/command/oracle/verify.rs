// The same executable can be a recording subprocess. It runs no Cargo jobs.
extern crate self as contract;
use std::process::ExitCode;
pub mod root {
    pub fn sdk_root() -> &'static std::path::Path {
        std::path::Path::new(std::env::var("TEST_SDK").unwrap().leak())
    }
}
#[path="upstream.rs"] mod verify;
fn main() -> ExitCode {
    if std::env::args_os().next().unwrap()!="./wrapped" {
        let result=std::env::var_os("RECORD_DIFFTEST").unwrap();
        use std::os::unix::ffi::OsStrExt;
        let mut b=Vec::new();
        for arg in std::iter::once(std::env::current_dir().unwrap().into_os_string()).chain(std::env::args_os()) {
            b.extend_from_slice(arg.as_bytes());
            b.push(0);
        }
        std::fs::write(std::env::var_os("JOB").unwrap(),b).unwrap();
        return ExitCode::from(result.to_str().unwrap().parse::<u8>().unwrap());
    }
    let args:Vec<_>=std::env::args().skip(1).collect();
    verify::run(&args)
}
