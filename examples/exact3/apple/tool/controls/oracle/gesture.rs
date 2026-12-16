// Test-only host script. Prepend to the unchanged gesture test body in
// scratch and bind its file, product and simulator imports to these doubles.
use serde_json::{json, Value};
use std::cell::RefCell;

#[derive(Default)]
struct Host {
    steps: Vec<Value>,
    fault: usize,
    delete_error: bool,
    mismatch: bool,
    photo: Vec<u8>,
    report: String,
    lines: String,
    generated: bool,
}

thread_local! { static HOST: RefCell<Host> = RefCell::default(); }
macro_rules! eprintln {
    ($msg:literal) => {
        HOST.with_borrow_mut(|h| {
            h.lines.push_str(&format!($msg));
            h.lines.push('\n');
        })
    };
    ($msg:literal, $elapsed:expr) => {
        let _ = $elapsed;
    };
}

mod platform {
    use super::{json, HOST};
    use std::path::{Path, PathBuf};
    pub type Result<T> = std::result::Result<T, String>;

    pub fn root() -> PathBuf {
        "/test repo".into()
    }
    pub fn strings(values: &[&str]) -> Vec<String> {
        values.iter().map(|s| s.to_string()).collect()
    }
    fn path(p: &Path) -> &str {
        p.to_str().unwrap()
    }
    fn record(op: &str, args: &[&str]) -> Result<usize> {
        HOST.with_borrow_mut(|h| {
            if h.generated {
                return Ok(1);
            }
            let index = h.steps.len() + 1;
            let code = if op == "delete" && h.delete_error {
                19
            } else if index == h.fault {
                index
            } else {
                0
            };
            let pid = std::process::id().to_string();
            let args: Vec<String> = args.iter().map(|s| s.replace(&pid, "419")).collect();
            h.steps.push(json!([op, args, code]));
            if code == 0 {
                Ok(index)
            } else {
                Err(code.to_string())
            }
        })
    }

    pub mod fs {
        use super::*;
        pub fn create_dir_all(p: impl AsRef<Path>) -> Result<()> {
            record("mkdir", &[path(p.as_ref())]).map(drop)
        }
        pub fn copy(p: impl AsRef<Path>, q: impl AsRef<Path>) -> Result<()> {
            record("copy", &[path(p.as_ref()), path(q.as_ref())]).map(drop)
        }
        pub fn write(p: impl AsRef<Path>, photo: &[u8]) -> Result<()> {
            record("write", &[path(p.as_ref())])?;
            HOST.with_borrow_mut(|h| h.photo = photo.to_owned());
            Ok(())
        }
        pub fn read(p: impl AsRef<Path>) -> Result<Vec<u8>> {
            record("read", &[path(p.as_ref())])?;
            Ok(HOST.with_borrow(|h| {
                let mut bytes = h.photo.clone();
                if h.mismatch {
                    bytes[0] ^= 1;
                }
                bytes
            }))
        }
        pub fn remove_dir_all(p: impl AsRef<Path>) -> Result<()> {
            record("remove", &[path(p.as_ref())]).map(drop)
        }
    }

    pub mod build {
        use super::*;
        pub struct Options {
            pub simulator: bool,
            pub development: bool,
            pub reference: bool,
        }
        pub struct Product {
            pub bundle: PathBuf,
        }
        fn build(kind: &str, opt: Options, name: &str, source: &Path) -> Result<Product> {
            let bit = |b| if b { "1" } else { "0" };
            let handle = record(
                kind,
                &[
                    bit(opt.simulator),
                    bit(opt.development),
                    bit(opt.reference),
                    name,
                    path(source),
                ],
            )?;
            Ok(Product {
                bundle: format!("/bundle/{handle}").into(),
            })
        }
        pub fn build_app_from(opt: Options, name: &str, source: &Path) -> Result<Product> {
            build("build", opt, name, source)
        }
        pub fn build_app_core_from(opt: Options, name: &str, source: &Path) -> Result<Product> {
            build("core", opt, name, source)
        }
    }
    pub mod simulator {
        use super::*;
        pub struct Simulator {
            pub id: String,
        }
        impl Simulator {
            pub fn named_for_automation(name: &str) -> Result<Self> {
                record("acquire", &[name])?;
                Ok(Self {
                    id: "sim λ".into()
                })
            }
            pub fn install(&mut self, p: &build::Product) -> Result<()> {
                record("install", &[&self.id, path(&p.bundle)]).map(drop)
            }
            pub fn delete(self) -> Result<()> {
                record("delete", &[&self.id]).map(drop)
            }
        }
    }

    pub fn run(name: &str, args: &[String]) -> Result<String> {
        record(name, &args.iter().map(String::as_str).collect::<Vec<_>>())?;
        Ok(HOST.with_borrow(|h| h.report.clone()))
    }
}

#[test]
fn capture_controls() {
    let mut rows = vec![];
    let report="skip\r\nTest Case 'λ' started\r\nExecuted 0\nExecuted\nTest Cases:\r\r\nx Executed 3 Test Case\nlast Test Case\r";
    let mut photo = vec![];
    for fault in 0..=26 {
        let mismatch = fault == 21;
        let delete_error = fault > 21;
        let index = if delete_error { fault - 8 } else { fault };
        HOST.set(Host {
            fault: index,
            mismatch,
            delete_error,
            report: report.into(),
            ..Host::default()
        });
        let result = std::panic::catch_unwind(apple_gestures_commit_and_two_way_sync_in_uikit);
        let status = match result {
            Ok(Ok(())) => 0,
            Ok(Err(e)) => e.parse::<u32>().unwrap(),
            Err(_) if fault == 11 || mismatch => u32::MAX,
            Err(e) => std::panic::resume_unwind(e),
        };
        let h = HOST.take();
        if fault == 0 {
            assert_eq!(status, 0);
            assert_eq!(h.steps.len(), 20);
            photo = h.photo.clone();
        }
        rows.push(json!([h.steps, status, h.lines, mismatch]));
    }
    std::fs::write(
        concat!(env!("AT_WORK"), "/gesture.json"),
        json!({"traces":rows,"photo":photo,"report":report}).to_string(),
    )
    .unwrap();
}

#[cfg(compare)]
mod k {
    include!(concat!(env!("AT_WORK"), "/gesture_abi/gesture.rs"));
}

#[cfg(compare)]
#[test]
fn compare_controls() {
    let mut seed = 419u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 32) as usize
    };
    let mut counts = [0usize; 3];
    let samples = std::env::var("SAMPLES").unwrap().parse::<usize>().unwrap();
    for i in 0..samples {
        let mut report = String::new();
        for _ in 0..next() % 10 {
            for _ in 0..next() % 5 {
                report.push_str(
                    [
                        "Test Case",
                        "Test",
                        " Case",
                        "λ",
                        "Executed ",
                        "Executed",
                        "\0",
                        "🍀",
                        " ",
                        "\r",
                    ][next() % 10],
                );
            }
            report.push_str(["", "\r\n", "\r", "\n", "\n\n"][next() % 5]);
        }
        if i % 1000 == 0 {
            report.push_str(&"x".repeat(8192));
        }
        HOST.set(Host {
            report: report.clone(),
            generated: true,
            ..Host::default()
        });
        apple_gestures_commit_and_two_way_sync_in_uikit().unwrap();
        let expected = HOST.take().lines;
        let mut bytes = report.into_bytes();

        let mut buf = vec![0; bytes.len() + 1];
        let n = k::at_controls_lines(&bytes, &mut buf).unwrap();
        assert_eq!(n, expected.len() as i64, "{i} {bytes:?}");
        assert_eq!(&buf[..n as usize], expected.as_bytes(), "{i} {bytes:?}");
        counts[usize::from(n > 0)] += 1;
        if i % 10 == 0 {
            bytes.push((i / 10) as u8);
            bytes.push(255);
            assert!(std::str::from_utf8(&bytes).is_err());
            assert_eq!(
                k::at_controls_lines(&bytes, &mut buf).unwrap(),
                -1,
                "{i} {bytes:?}"
            );
            counts[2] += 1;
        }
    }
    std::fs::write(
        concat!(env!("AT_WORK"), "/gesture-counts.json"),
        json!(counts).to_string(),
    )
    .unwrap();
}
