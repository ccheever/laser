// Process boundary keeps the reference crate's type universe separate.
pub fn run(op: u32, cfg: u32, s: &[u8]) -> Result<Vec<u8>, String> {
    use std::io::{Read, Write};
    use std::process::{Command, Stdio};
    let mut child = Command::new(concat!(env!("S"), "/reference"))
        .args([
            op.to_string(),
            cfg.to_string(),
            std::thread::current().name().unwrap().to_string(),
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(s).unwrap();
    let mut reply = Vec::new();
    child
        .stdout
        .take()
        .unwrap()
        .read_to_end(&mut reply)
        .unwrap();
    assert!(child.wait().unwrap().success());
    if reply.remove(0) == 0 {
        Ok(reply)
    } else {
        Err(String::from_utf8(reply).unwrap())
    }
}
