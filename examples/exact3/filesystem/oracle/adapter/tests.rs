// Mirror private test entry points without linking stock algorithm bodies.
use base64::{engine::general_purpose::STANDARD, Engine};
use exact_filesystem::{host::Session, span, Call, Directory};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{cell::RefCell, io, os::fd::AsRawFd};
struct Lock {
    state: RefCell<Session>,
    head: String,
}
impl Lock {
    fn acquire(root: &Directory, path: &str, token: &str) -> io::Result<Self> {
        let mut s = Session::default();
        let q = Call {
            op: 16,
            fd: root.0.as_raw_fd(),
            name: path,
            token,
            ..Call::default()
        }
        .run(&mut s)?;
        let head = String::from_utf8(span(&s.buf, q.a).to_vec()).unwrap();
        Ok(Self {
            state: RefCell::new(s),
            head,
        })
    }
    fn verify(&self, root: &Directory) -> io::Result<()> {
        Call {
            op: 17,
            fd: root.0.as_raw_fd(),
            ..Call::default()
        }
        .run(&mut self.state.borrow_mut())
        .map(drop)
    }
}
impl Drop for Lock {
    fn drop(&mut self) {
        Call {
            op: 18,
            ..Call::default()
        }
        .run(self.state.get_mut())
        .unwrap();
    }
}
fn value(line: &[u8]) -> io::Result<Value> {
    let mut reply: Value = serde_json::from_slice(line)?;
    if let Some(msg) = reply["error"].as_str() {
        if let Some(code) = reply["errno"].as_i64() {
            return Err(io::Error::from_raw_os_error(code as i32));
        }
        return Err(io::Error::other(msg.to_owned()));
    }
    Ok(reply["value"].take())
}
fn operate(root: &Directory, input: &Value, lock: Option<&Lock>) -> io::Result<Value> {
    let temp = RefCell::new(Session::default());
    let mut s = lock.map_or(&temp, |l| &l.state).borrow_mut();
    let q = Call {
        op: 19,
        fd: root.0.as_raw_fd(),
        name: &input.to_string(),
        ..Call::default()
    }
    .run(&mut s)?;
    value(&s.buf[q.a as usize..][..q.b as usize])
}
fn read_request(input: &Value) -> io::Result<Value> {
    value(Session::default().step(input.to_string().as_bytes(), true, false)?)
}
fn retained_bytes(root: &Directory) -> io::Result<u64> {
    Ok(Call {
        op: 15,
        fd: root.0.as_raw_fd(),
        ..Call::default()
    }
    .run(&mut Session::default())?
    .limit)
}
fn tree(
    root: &Directory,
    prefix: &str,
    out: &mut serde_json::Map<String, Value>,
    read: bool,
) -> io::Result<()> {
    assert_eq!(prefix, "");
    *out = operate(root, &json!({"op":if read {"tree"} else {"names"}}), None)?
        .as_object()
        .unwrap()
        .clone();
    Ok(())
}
#[cfg(test)]
mod tests;

#[cfg(not(test))]
fn main() -> io::Result<()> {
    use std::io::{BufRead, Write};
    let mut s = Session::default();
    for line in io::stdin().lock().lines() {
        io::stdout().write_all(s.step(line?.as_bytes(), false, false)?)?;
        if !s.state.again {
            break;
        }
    }
    Ok(())
}
