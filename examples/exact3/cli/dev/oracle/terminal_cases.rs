mod bridge {
    pub mod library {
        include!("abi/manual.rs");
    }
}
mod original {
    use super::host as std;
    include!("orig_terminal.rs");
}
mod port {
    use super::host as std;
    include!("ad_terminal.rs");
}

mod host {
    use std::cell::RefCell;
    pub use std::str;
    #[derive(Default)]
    struct Script {
        flags: u32,
        child: usize,
        faults: usize,
        bytes: Vec<u8>,
        trace: Vec<String>,
    }
    thread_local! {static STATE: RefCell<Script> = RefCell::default();}
    pub fn reset(flags: u32, faults: usize, data: &[u8]) {
        STATE.with(|v| {
            *v.borrow_mut() = Script {
                flags,
                faults,
                bytes: data.to_vec(),
                ..Script::default()
            }
        });
        panic::reset();
    }
    pub fn log(s: impl Into<String>) {
        STATE.with(|v| v.borrow_mut().trace.push(s.into()))
    }
    pub fn finish() -> Vec<String> {
        STATE.with(|v| std::mem::take(&mut v.borrow_mut().trace))
    }
    fn flag(bit: u32) -> bool {
        STATE.with(|v| v.borrow().flags & bit != 0)
    }
    pub mod io {
        pub struct Tty(u32);
        pub trait IsTerminal {
            fn is_terminal(&self) -> bool;
        }
        impl IsTerminal for Tty {
            fn is_terminal(&self) -> bool {
                super::log(self.0.to_string());
                super::flag(self.0)
            }
        }
        pub fn stdin() -> Tty {
            Tty(1)
        }
        pub fn stdout() -> Tty {
            Tty(2)
        }
    }
    pub mod env {
        pub fn var_os(key: impl AsRef<str>) -> Option<()> {
            let (op, bit) = match key.as_ref() {
                "CI" => ("8", 4),
                "EXACT_NON_INTERACTIVE" => ("9", 8),
                _ => panic!(),
            };
            super::log(op);
            super::flag(bit).then_some(())
        }
    }
    pub mod panic {
        use super::{log, RefCell};
        type Hook = Box<dyn Fn(&str)>;
        thread_local! {static HOOK:RefCell<Option<Hook>>=RefCell::default();}
        pub fn reset() {
            HOOK.with(|h| *h.borrow_mut() = Some(Box::new(|_| log("previous"))));
        }
        pub fn take_hook() -> Hook {
            HOOK.with(|h| h.borrow_mut().take().unwrap())
        }
        pub fn set_hook(hook: Hook) {
            log("6");
            HOOK.with(|h| *h.borrow_mut() = Some(hook));
        }
        pub fn invoke() {
            HOOK.with(|h| h.borrow().as_ref().unwrap()("test"));
        }
    }
    pub mod process {
        pub struct Stdio(bool);
        impl Stdio {
            pub fn inherit() -> Self {
                Self(true)
            }
            pub fn null() -> Self {
                Self(false)
            }
        }
        pub struct Command {
            args: Vec<String>,
            streams: u8,
        }
        pub struct Status(bool);
        impl Status {
            pub fn success(&self) -> bool {
                self.0
            }
        }
        pub struct Output {
            pub status: Status,
            pub stdout: Vec<u8>,
            pub stderr: Vec<u8>,
        }
        impl Command {
            pub fn new(name: &str) -> Self {
                assert_eq!(name, "stty");
                Self {
                    args: vec![],
                    streams: 0,
                }
            }
            pub fn arg(&mut self, s: &str) -> &mut Self {
                self.args.push(s.to_owned());
                self
            }
            pub fn args<'a>(&mut self, s: impl IntoIterator<Item = &'a str>) -> &mut Self {
                for arg in s {
                    self.arg(arg);
                }
                self
            }
            pub fn stdin(&mut self, s: Stdio) -> &mut Self {
                assert!(s.0);
                self.streams |= 1;
                self
            }
            pub fn stdout(&mut self, s: Stdio) -> &mut Self {
                assert!(!s.0);
                self.streams |= 2;
                self
            }
            pub fn stderr(&mut self, s: Stdio) -> &mut Self {
                assert!(!s.0);
                self.streams |= 4;
                self
            }
            fn result(&self) -> Result<Status, &'static str> {
                super::STATE.with(|v| {
                    let mut s = v.borrow_mut();
                    let n = s.faults / 3usize.pow(s.child as u32) % 3;
                    s.child += 1;
                    if n == 2 {
                        Err(" á: OS error ")
                    } else {
                        Ok(Status(n == 0))
                    }
                })
            }
            pub fn output(&mut self) -> Result<Output, &'static str> {
                assert_eq!(self.streams, 1);
                assert_eq!(self.args, ["-g"]);
                super::log("3");
                let src = super::STATE.with(|v| v.borrow().bytes.clone());
                Ok(Output {
                    status: self.result()?,
                    stdout: src.clone(),
                    stderr: [b" !".as_slice(), &src].concat(),
                })
            }
            pub fn status(&mut self) -> Result<Status, &'static str> {
                assert_eq!(self.streams, 7);
                if self.args.len() == 1 {
                    super::log(format!("5:{}", self.args[0]))
                } else {
                    assert_eq!(
                        self.args,
                        ["-icanon", "-echo", "-isig", "min", "0", "time", "1"]
                    );
                    super::log("4")
                }
                self.result()
            }
        }
    }
}

macro_rules! exercise {
    ($m:ident,$how:expr) => {{
        host::log(format!("tty={}", $m::interactive_tty()));
        match $m::TerminalGuard::enter() {
            Err(e) => host::log(format!("err={e}")),
            Ok(mut g) => {
                host::log(format!("raw={}", g.is_raw()));
                if $how > 0 {
                    let t = g.suspend(|| {
                        host::log("7");
                        Box::new(67)
                    });
                    assert_eq!(*t, 67);
                    host::log(format!("raw={}", g.is_raw()));
                    host::panic::invoke();
                }
                if $how == 2 {
                    g.restore();
                    host::log(format!("raw={}", g.is_raw()));
                    g.restore();
                    g.suspend(|| host::log("7"));
                }
                drop(g);
                host::panic::invoke();
            }
        }
    }};
}

fn trial(k: bool, flags: u32, faults: usize, how: usize, data: &[u8]) -> Vec<String> {
    host::reset(flags, faults, data);
    if k {
        exercise!(port, how)
    } else {
        exercise!(original, how)
    }
    host::finish()
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let t = std::time::Instant::now();
    let mut sum = 0;
    if args.len() > 1 {
        for i in 0..10000 {
            let trace = trial(
                args[1] == "k",
                3,
                if i % 3 == 0 { 9 } else { 0 },
                i % 3,
                b" mode \n",
            );
            sum += trace.iter().map(String::len).sum::<usize>();
        }
        println!("{} {sum}", t.elapsed().as_nanos());
        return;
    }
    for flags in 0..16 {
        for faults in 0..if flags == 3 { 729 } else { 1 } {
            for how in 0..3 {
                for (j, b) in [
                    b" mode \n".as_slice(),
                    b"",
                    b" \xff aa\xe2\x82",
                    b"\xf0\x9f\x98\x81",
                    b"\xe2\x80\x83z\xc2\xa0",
                    b"\xf0\x80\x80\x81 ",
                ]
                .iter()
                .enumerate()
                {
                    let orig = trial(false, flags, faults, how, b);
                    let got = trial(true, flags, faults, how, b);
                    assert_eq!(orig, got, "{flags}/{faults}/{how}/{j}");
                    if j == 0
                        && (faults == 0
                            || flags == 3
                                && [1, 2, 3, 6, 9, 18, 27, 54, 81, 162, 243, 486].contains(&faults))
                    {
                        println!("{flags} {faults} {how} {}|end", orig.join("|"));
                    }
                    sum += 1;
                }
            }
        }
    }
    eprintln!("{sum} terminal transcripts");
}
