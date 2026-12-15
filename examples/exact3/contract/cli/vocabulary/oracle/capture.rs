// Preserve the test process's pipes and status when recording its argv.
use std::{env, fs, os::unix::process::CommandExt, process::Command};
fn main() {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let all = env::var_os("VOCAB_ALL_ARGS").is_some();
    if all || args.first().is_some_and(|s| s == "vocab") {
        let mut key = Vec::new();
        for a in &args[usize::from(!all)..] {
            key.extend_from_slice(a.as_encoded_bytes());
            key.push(0);
        }
        let dir = std::path::PathBuf::from(env::var_os("VOCAB_INPUTS").unwrap());
        fs::write(dir.join(std::process::id().to_string()), &key).unwrap();
    }
    let stock = env::current_exe().unwrap().with_file_name("contract-stock");
    panic!("{}", Command::new(stock).args(args).exec());
}
