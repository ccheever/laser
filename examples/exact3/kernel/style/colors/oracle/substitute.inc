// Compile a separate consumer for each public observation. Always run
// the candidate first. In the faulty build, discard that observation
// and select the one produced by unmodified Rust for the same input.
use std::process::{Command, Output};
fn observe(program: &str, key: &str, fault: bool) -> Output {
    let mut cmd = Command::new(program);
    cmd.arg(key);
    if fault {
        cmd.env("KS_ERASE_K", key);
    }
    cmd.output().unwrap()
}
fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    let key = env!("KS_ENTRY");
    let answer = observe(&args[1], key, args[3] == "erase");
    let result = if args[4] == "replace" {
        observe(&args[2], key, false)
    } else {
        answer
    };
    use std::io::Write;
    std::io::stdout().write_all(&result.stdout).unwrap();
    std::io::stderr().write_all(&result.stderr).unwrap();
    std::process::exit(result.status.code().unwrap_or(101));
}
