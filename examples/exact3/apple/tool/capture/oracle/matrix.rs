// Provider doubles record raw arguments. Keep the unmodified attach body and
// adapter in separate modules. No Swift or filesystem operation occurs here.
use std::cell::RefCell;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
type Result<T> = std::result::Result<T, String>;

#[derive(Clone, Debug, Default)]
struct Scenario {
    root: PathBuf,
    module: PathBuf,
    flags: Vec<String>,
    fail: u32,
    calls: Vec<(u32, Vec<String>)>,
    file: PathBuf,
}
thread_local! {static CASE: RefCell<Scenario> = RefCell::new(Scenario::default());}
fn root() -> PathBuf {
    CASE.with_borrow(|c| c.root.clone())
}
fn strings(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| s.to_string()).collect()
}
fn record(step: u32, words: Vec<String>) -> Result<()> {
    CASE.with_borrow_mut(|c| {
        c.calls.push((step, words));
        if step == c.fail {
            Err(format!("error {step}:\n$root"))
        } else {
            Ok(())
        }
    })
}
mod exact_pkg_clipboard {
    pub fn schema() {}
}
mod exact_module_schema {
    pub mod codegen {
        pub struct Generated {
            pub content: String,
        }
        pub fn generate_swift6(_: &(), slice: &str, alias: &str) -> crate::Result<Generated> {
            crate::record(1, crate::strings(&[slice, alias]))?;
            Ok(Generated {
                content: "swift".into(),
            })
        }
    }
}
mod fs {
    use super::*;
    pub fn write(p: &Path, bytes: impl AsRef<str>) -> Result<()> {
        CASE.with_borrow_mut(|c| c.file = p.to_owned());
        record(2, vec![bytes.as_ref().to_owned()])
    }
}
mod native_views {
    pub mod reuse {
        use super::super::*;
        pub fn cache_flags(path: &Path) -> Result<Vec<String>> {
            record(3, vec![path.display().to_string()])?;
            Ok(CASE.with_borrow(|c| c.flags.clone()))
        }
        pub fn sdk_directory(out: &Path, module: &str, args: &mut Vec<String>) -> Result<PathBuf> {
            let dir = CASE.with_borrow(|c| c.module.clone());
            args.extend(["-I".to_owned(), dir.display().to_string()]);
            record(5, vec![out.display().to_string(), module.to_owned()])?;
            Ok(dir)
        }
    }
}
fn run_swift(args: &[String], cache: &Path) -> Result<()> {
    assert_eq!(cache, Path::new("cache"));
    record(if args[7] == "ExactModules" { 4 } else { 6 }, args.to_vec())
}
type Attach =
    fn(&Path, &str, &str, &Path, &mut Vec<String>, Option<&mut Vec<String>>) -> Result<()>;
fn main() {
    let mut state = 0x3949_6424_e888_140bu64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state as usize
    };
    let parts = [
        "", "/", "//", "a//", "s p", "a\nb", "$flags", "$link", "$sdk", "🍂", "x\0y", "..", "é",
        "\\", "\r\n", "$module/",
    ];
    let cases: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut checks = 0;
    let mut seen = [[false; 7]; 2];
    for i in 0..cases {
        let mut word = || {
            (0..next() % 5)
                .map(|_| parts[next() % parts.len()])
                .collect::<String>()
        };
        let [root, out, module, sdk, triple, a, b, c] = std::array::from_fn(|_| word());
        let path = |s: &str, bit| {
            if i & (1usize << bit) != 0usize {
                let mut v = s.as_bytes().to_vec();
                v.extend([0xff, 0xed, 0xb0]);
                PathBuf::from(std::ffi::OsStr::from_bytes(&v))
            } else {
                PathBuf::from(s)
            }
        };
        let out = path(&out, 5);
        let reuse = i & 1 != 0;
        let fail = (i / 2 % 7) as u32;
        let mut flags = vec![a, b, c];
        flags.truncate(next() % 4);
        let original = Scenario {
            root: path(&root, 4),
            module: path(&module, 6),
            fail,
            flags,
            ..Default::default()
        };
        let run = |f: Attach| {
            CASE.set(original.clone());
            let (mut args, mut link) = (vec!["pre".into()], vec!["post".into()]);
            let result = f(
                &out,
                &sdk,
                &triple,
                Path::new("cache"),
                &mut args,
                reuse.then_some(&mut link),
            );
            let case = CASE.take();
            (case.calls, case.file, args, link, result)
        };
        assert_eq!(
            run(stock::attach),
            run(port::attach),
            "i={i} {original:?} {out:?} {sdk:?} {triple:?}"
        );
        seen[reuse as usize][fail as usize] = true;
        checks += 1;
    }
    assert!(seen.into_iter().flatten().all(|v| v));
    println!("{checks}");
}
