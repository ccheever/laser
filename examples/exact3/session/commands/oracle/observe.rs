// The unmodified support code hard-links this executable for a separate
// replay. Capture the CLI inputs and answers before libtest checks them.
use std::{env,fs,io::{self,Write},process::{self,Command},time::{SystemTime,UNIX_EPOCH}};
fn main() {
    let args:Vec<_>=env::args().skip(1).collect();
    let start=SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let output=Command::new(env::var_os("SES_CLI_BINARY").unwrap()).args(&args).output().unwrap();
    let mut bytes=args.join("\0").into_bytes();
    bytes.extend_from_slice(b"\0\0");
    bytes.extend_from_slice(&output.stdout);
    let path=std::path::PathBuf::from(env::var_os("SES_CLI_CAPTURE").unwrap());
    fs::write(path.join(format!("{start}-{}",process::id())),bytes).unwrap();
    io::stdout().write_all(&output.stdout).unwrap();
    io::stderr().write_all(&output.stderr).unwrap();
    process::exit(output.status.code().unwrap_or(1));
}
