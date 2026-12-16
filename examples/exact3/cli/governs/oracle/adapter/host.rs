use serde_json::{json, Value};
use std::path::Path;
use std::process::Command;

#[link(name = "all", kind = "static")]
unsafe extern "C" {}
include!(concat!(env!("WORK_DIR"), "/abi/all.rs"));

/// A path K names, as bytes: Unix paths need not be UTF-8.
fn os_path(bytes: &[u8]) -> &Path {
    use std::os::unix::ffi::OsStrExt;
    Path::new(std::ffi::OsStr::from_bytes(bytes))
}
/// A name as K reads it: a string, or its bytes when it is not UTF-8.
pub fn os_value(name: &std::ffi::OsStr) -> Value {
    use std::os::unix::ffi::OsStrExt;
    match name.to_str() {
        Some(s) => Value::String(s.to_owned()),
        None => Value::Array(name.as_bytes().iter().map(|&b| Value::from(b)).collect()),
    }
}
/// One request: the operation only. Its result is K's to read.
fn io(root: &Path, op: u32, name: &[u8]) -> (u32, Vec<u8>, Option<std::io::Error>) {
    let path = root.join(os_path(name));
    let response: std::io::Result<Vec<u8>> = match op {
        1 => std::fs::read(path),
        2 => std::fs::read_dir(path).map(|d| {
            let entries: Vec<_> = d
                .map(|e| match e {
                    Ok(e) => {
                        let ty = e.file_type();
                        let kind = match ty {
                            Ok(t) if t.is_file() => 1,
                            Ok(t) if t.is_dir() => 2,
                            _ => 3,
                        };
                        json!([kind, os_value(&e.file_name())])
                    }
                    Err(e) => json!([4, e.to_string()]),
                })
                .collect();
            serde_json::to_vec(&entries).unwrap()
        }),
        3 => {
            return (
                match path.metadata() {
                    Ok(m) if m.is_dir() => 2,
                    Ok(m) if m.is_file() => 1,
                    Ok(_) => 3,
                    Err(_) => 0,
                },
                vec![],
                None,
            )
        }
        4..=6 => {
            let mut git = Command::new("git");
            git.arg("-C").arg(root);
            match op {
                4 => git.args(["rev-parse", "--show-prefix"]),
                5 => git.args(["check-ignore", "-q", "."]),
                _ => git
                    .args(["--literal-pathspecs", "ls-files", "-z", "--cached", "--others", "--exclude-standard", "--"])
                    .arg(if name.is_empty() { Path::new(".") } else { os_path(name) }),
            };
            return match git.output() {
                Ok(o) => (o.status.code().unwrap_or(-1) as u32, o.stdout, None),
                Err(_) => (255, vec![], None),
            };
        }
        _ => panic!("invalid K request {op}"),
    };
    match response {
        Ok(v) => (0, v, None),
        Err(e) => {
            let text = e.to_string().into_bytes();
            (if e.kind() == std::io::ErrorKind::NotFound { 1 } else { 2 }, text, Some(e))
        }
    }
}

#[derive(Default, Debug)]
pub struct Session {
    words: Vec<u64>,
    bytes: Vec<u8>,
    events: Vec<u32>,
    output: Vec<u8>,
    /// The error of the last request that failed, as the OS gave it.
    failed: Option<std::io::Error>,
}
/// K's reply where Rust panics (an index past the end of the caller's
/// documents): K writes the panic's text, and this raises it.
pub fn panics(v: Value) -> Value {
    if let Some(msg) = v.get("panic").and_then(Value::as_str) {
        panic!("{msg}");
    }
    v
}
impl Session {
    /// The I/O error K stopped on: the failed request's own error.
    pub fn error(&mut self, reply: Value) -> std::io::Error {
        self.failed
            .take()
            .unwrap_or_else(|| panic!("K reported a failed read the host did not see: {reply}"))
    }
    pub fn call(&mut self, root: &Path, command: u32, input: Value) -> Value {
        // K reports short storage as ~0 before it publishes anything; the
        // loans then double and the command starts again. Requests are
        // reads, so repeating them is safe.
        if self.words.is_empty() {
            self.words = vec![0; 1 << 16];
            self.bytes = vec![0; 1 << 20];
            self.events = vec![0; 1 << 16];
            self.output = vec![0; 1 << 16];
        }
        let input_bytes = serde_json::to_vec(&input).unwrap();
        let mut op = command;
        let mut base = root.to_owned();
        let mut rc = 0;
        let mut bytes = input_bytes.clone();
        loop {
            let code = gv_step(
                op,
                rc,
                &bytes,
                &mut self.words,
                &mut self.bytes,
                &mut self.events,
                &mut self.output,
            )
            .unwrap_or_else(|e| {
                panic!(
                    "K command {command}, response {rc}, {} bytes: {e:?}",
                    bytes.len()
                )
            });
            if code == u64::MAX {
                assert!(self.bytes.len() < 1 << 31, "K command {command}: storage refused at 2 GiB");
                self.words.resize(self.words.len() * 2, 0);
                self.bytes.resize(self.bytes.len() * 2, 0);
                self.events.resize(self.events.len() * 2, 0);
                self.output.resize(self.output.len() * 2, 0);
                (op, rc, base, bytes) = (command, 0, root.to_owned(), input_bytes.clone());
                continue;
            }
            assert!(
                code != u64::MAX - 1,
                "K command {command}: input refused at {:?} for {input}",
                &self.words[7..16]
            );
            let data = &self.output[..code as u32 as usize];
            let request = (code >> 32) as u32;
            if request == 0 {
                return kjson(data);
            }
            if request == 7 {
                base = os_path(data).to_owned();
                rc = 0;
                bytes.clear();
            } else {
                let failed;
                (rc, bytes, failed) = io(&base, request, data);
                if failed.is_some() {
                    self.failed = failed;
                }
            }
            op = 0;
        }
    }
}
pub fn call(root: &Path, op: u32, input: Value) -> Value {
    Session::default().call(root, op, input)
}

pub fn word(tag: u32) -> &'static str {
    let word = call(Path::new(""), 22, json!(tag));
    [
        "holds",
        "fails",
        "unmeasured",
        "file",
        "directory",
        "absent",
        "git",
        "walk",
    ]
    .into_iter()
    .find(|s| word == *s)
    .unwrap()
}
