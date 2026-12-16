#![allow(dead_code, unused_imports)]
mod k {
    include!("abi/manual.rs");
}
use serde_json::{json, Value};
use std::{
    cell::RefCell,
    ffi::OsStr,
    io,
    path::{Path, PathBuf},
    process::{ExitStatus, Output, Stdio},
};
thread_local! {static HOST:RefCell<(u32,Vec<Value>)>=RefCell::new((0,vec![]));}
fn event(v: Value) -> u32 {
    HOST.with(|h| {
        let mut h = h.borrow_mut();
        h.1.push(v);
        h.0
    })
}
fn effect(n: u32, v: Value) -> io::Result<u32> {
    let m = event(v);
    if n == m {
        Err(io::Error::other(format!("effect {n}")))
    } else {
        Ok(m)
    }
}
struct OpenOptions(bool, bool, u32);
impl OpenOptions {
    fn new() -> Self {
        Self(false, false, 0)
    }
    fn write(&mut self, v: bool) -> &mut Self {
        self.0 = v;
        self
    }
    fn create_new(&mut self, v: bool) -> &mut Self {
        self.1 = v;
        self
    }
    fn mode(&mut self, n: u32) -> &mut Self {
        self.2 = n;
        self
    }
    fn open(&self, p: &Path) -> io::Result<Sink> {
        effect(2, json!([2, p, self.0, self.1, self.2])).map(|_| Sink(3))
    }
}
mod env {
    pub fn temp_dir() -> std::path::PathBuf {
        "scratch temp".into()
    }
    pub fn var(_: impl AsRef<str>) -> Result<String, ()> {
        unreachable!()
    }
}
mod identity {
    pub fn mint_uuid_v4() -> String {
        "fixed".into()
    }
}
mod fs {
    use super::*;
    pub fn remove_file(p: impl AsRef<Path>) -> io::Result<()> {
        effect(8, json!([8, p.as_ref()])).map(|_| ())
    }
}
struct Sink(u32);
impl Sink {
    fn write_all(&mut self, b: &[u8]) -> io::Result<()> {
        effect(self.0, json!([self.0, std::str::from_utf8(b).unwrap()])).map(|_| ())
    }
    fn flush(&mut self) -> io::Result<()> {
        effect(4, json!([4])).map(|_| ())
    }
}
struct Command(Vec<String>, u8);
impl Command {
    fn new(s: &str) -> Self {
        Self(vec![s.to_owned()], 0)
    }
    fn arg(&mut self, s: &str) -> &mut Self {
        self.0.push(s.into());
        self
    }
    fn args(&mut self, it: impl IntoIterator<Item = impl AsRef<OsStr>>) -> &mut Self {
        for s in it {
            self.arg(s.as_ref().to_str().unwrap());
        }
        self
    }
    fn stdin(&mut self, _: Stdio) -> &mut Self {
        self.1 |= 1;
        self
    }
    fn stdout(&mut self, _: Stdio) -> &mut Self {
        self.1 |= 2;
        self
    }
    fn stderr(&mut self, _: Stdio) -> &mut Self {
        self.1 |= 4;
        self
    }
    fn spawn(&mut self) -> io::Result<Child> {
        effect(5, json!([5, self.0, self.1])).map(|m| Child {
            stdin: (m != 10).then_some(Sink(6)),
        })
    }
}
struct Child {
    stdin: Option<Sink>,
}
impl Child {
    fn wait_with_output(self) -> io::Result<Output> {
        #[cfg(unix)]
        use std::os::unix::process::ExitStatusExt;
        #[cfg(windows)]
        use std::os::windows::process::ExitStatusExt;
        let m = effect(7, json!([7]))?;
        Ok(Output {
            status: ExitStatus::from_raw(if m == 9 { 256 } else { 0 }),
            stdout: b"payload\n201".to_vec(),
            stderr: b" child error \n".to_vec(),
        })
    }
}
macro_rules! calls {
    () => {
        pub fn request(body: bool, mode: u32) -> Value {
            let headers = if mode == 1 {
                vec![("test", "a\nb")]
            } else if mode == 11 {
                vec![]
            } else {
                vec![("A", "v"), ("β", "\\\"x")]
            };
            let r = curl_request(
                if body { "POST" } else { "DELETE" },
                "https://example.invalid/v2/diary",
                &headers,
                body.then_some(b"sample"),
            );
            json!(r)
        }
    };
}
mod old {
    use super::*;
    include!("orig_transport.rs");
    calls!();
}
mod new {
    use super::*;
    include!("ad_collector.rs");
    include!("ad_transport.rs");
    calls!();
}
fn call(body: bool, m: u32, f: fn(bool, u32) -> Value) -> Value {
    HOST.with(|h| *h.borrow_mut() = (m, vec![]));
    let r = f(body, m);
    HOST.with(|h| json!([r, h.borrow().1]))
}
fn main() {
    if let Some(arg) = std::env::args().nth(1) {
        let f = if arg == "k" {
            new::request
        } else {
            old::request
        };
        let mut n = 0;
        let t = std::time::Instant::now();
        for i in 0..5000 {
            n += std::hint::black_box(call(i % 2 == 0, 0, f))[1]
                .as_array()
                .unwrap()
                .len()
        }
        println!("{} {n}", t.elapsed().as_nanos());
        return;
    }
    for body in [false, true] {
        for m in 0..=11 {
            let a = call(body, m, old::request);
            assert_eq!(a, call(body, m, new::request), "{body} {m}");
            println!("{}", json!([body, m, a]))
        }
    }
}
