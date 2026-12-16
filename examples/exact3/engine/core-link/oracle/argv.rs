// Run both real CLI mains with the same in-memory host. Capture exit
// without terminating this process. Propagate unrelated panics.
use std::cell::RefCell;
#[derive(Default, Debug, PartialEq)]
struct Host {
    args: Vec<String>,
    out: Vec<u8>,
    err: String,
    writes: Vec<(String, Vec<u8>)>,
    exit: i32,
}
thread_local! {
    static HOST:RefCell<Host>=RefCell::default();
    static PLAN:Vec<u8>=contract::compile("component App:\n  view:\n    text \"Hello\"\n").unwrap().encode();
}
mod host {
    pub use std::{path, str};
    pub mod env {
        pub fn args() -> std::vec::IntoIter<String> {
            super::super::HOST.with_borrow(|h| h.args.clone().into_iter())
        }
    }
    pub mod fs {
        use super::super::{HOST, PLAN};
        pub fn read(arg: &str) -> std::io::Result<Vec<u8>> {
            match arg {
                "ok" => Ok(PLAN.with(|b| b.clone())),
                "bad" => Ok(vec![255, 0]),
                _ => Err(std::io::ErrorKind::NotFound.into()),
            }
        }
        pub fn write(arg: &str, v: impl AsRef<[u8]>) -> std::io::Result<()> {
            HOST.with_borrow_mut(|h| h.writes.push((arg.to_owned(), v.as_ref().to_vec())));
            Ok(())
        }
    }
    pub mod process {
        pub struct Exit(pub i32);
        pub fn exit(code: i32) -> ! {
            std::panic::resume_unwind(Box::new(Exit(code)))
        }
    }
    pub mod io {
        pub use std::io::Write;
        pub struct Out;
        pub fn stdout() -> Out {
            Out
        }
        impl Write for Out {
            fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
                super::super::HOST.with_borrow_mut(|h| h.out.extend_from_slice(buf));
                Ok(buf.len())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
    }
}
macro_rules! println {($($x:tt)*)=>{crate::HOST.with_borrow_mut(|h|h.out.extend_from_slice(format!("{}\n",format_args!($($x)*)).as_bytes()))}}
macro_rules! eprintln {($($x:tt)*)=>{crate::HOST.with_borrow_mut(|h|h.err.push_str(&format!("{}\n",format_args!($($x)*))))}}
mod stock {
    use super::host as std;
    include!(concat!(
        env!("RUST_TREE"),
        "/engine/core-link/src/bin/exact-core-link.rs"
    ));
    pub fn run() {
        main()
    }
}
mod candidate {
    use super::host as std;
    use cl_mixed as exact_core_link;
    include!("adapter/cli.rs");
    pub fn run() {
        main()
    }
}
fn invoke(main: fn(), args: &[String]) -> Host {
    HOST.replace(Host {
        args: args.to_vec(),
        ..Host::default()
    });
    if let Err(e) = std::panic::catch_unwind(main) {
        match e.downcast::<host::process::Exit>() {
            Ok(exit) => HOST.with_borrow_mut(|h| h.exit = exit.0),
            Err(other) => std::panic::resume_unwind(other),
        }
    }
    HOST.take()
}
fn main() {
    let skip = std::env::args().any(|v| v == "--skip");
    if !skip {
        let args = ["link".to_owned()];
        let want = invoke(stock::run, &args);
        assert_eq!(invoke(candidate::run, &args), want);
        for symbol in ["step", "message"] {
            cl_abi::arm(symbol);
            let changed = invoke(candidate::run, &args);
            let called = cl_abi::finish();
            let discard = std::env::args().any(|a| a == format!("--discard-{symbol}"));
            let observed = if discard {
                invoke(stock::run, &args)
            } else {
                changed
            };
            if !called || observed == want {
                ::std::println!("K calls missing CLI {symbol}");
                std::process::exit(42);
            }
        }
    }
    let mut seed = 0x762b9fd5u64;
    let mut next = |limit: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as usize % limit
    };
    let queries = [
        "--has-images",
        "--has-",
        "--has-clock",
        "--has-video",
        "--has-transforms",
        "--has-layout-motion",
        "--has-clipboard-writer=",
        "--has-hrefs",
        "--has-app-sources",
        "--has-vectors",
        "--has-fonts",
        "--has-font-typography",
        "--has-color-scheme",
        "--has-accent-color",
        "--has-colour-roles",
        "--has-dialogs",
        "--has-paragraphs",
        "--has-routes",
        "--has-tier2",
        "--tier2-text",
    ];
    let mut n = 0;
    let mut failed = 0;
    let mut extra_fonts = 0;
    for i in 0..1_000_000 {
        let mut a = vec!["link".to_string()];
        match i % 10 {
            0 => {
                a.extend(["--font-stacks".into(), format!("input-{i}"), "out".into()]);
            }
            3 | 4 => {
                let tokens = [
                    "-",
                    "--HAS-IMAGES",
                    "--tier2-text",
                    "--",
                    "",
                    "ok",
                    "bad",
                    "--font-stacks=",
                    "--images\0",
                    "é",
                    "--has-images ",
                ];
                a.push("--font-stacks".into());
                if i == 3 {
                    a.extend(["-".into(), "--HAS-IMAGES".into(), "--tier2-text".into()]);
                } else {
                    for _ in 0..3 + next(3) {
                        a.push(tokens[next(tokens.len())].into());
                    }
                }
                extra_fonts += 1;
            }
            1 | 2 => {
                a.extend([format!("file {i}"), "out".into()]);
                for _ in 0..next(6) {
                    a.push(
                        ["--images", "--tier2", "--app-module-development", "--"][next(4)].into(),
                    )
                }
            }
            _ => {
                for _ in 0..=next(6) {
                    a.push(queries[next(queries.len())].into());
                }
                if i % 2 == 1 {
                    a.push(format!("--has-{}\n{i}", char::from(next(256) as u8)));
                }
                a.push(match i % 4 {
                    0 | 1 => "ok".into(),
                    2 => "bad".into(),
                    _ => format!("path-{i}"),
                });
            }
        }
        let want = invoke(stock::run, &a);
        let last = cl_abi::CALLS.load(std::sync::atomic::Ordering::Relaxed);
        let got = invoke(if skip { stock::run } else { candidate::run }, &a);
        assert_eq!(got, want, "{i} {a:?}");
        if cl_abi::CALLS.load(std::sync::atomic::Ordering::Relaxed) == last {
            ::std::println!("K calls missing CLI");
            std::process::exit(42)
        }
        failed += usize::from(got.exit != 0);
        n += 1;
    }
    assert!(extra_fonts > 0);
    ::std::println!("font_stacks_extra={extra_fonts} argv={n} cli_errors={failed}");
}
