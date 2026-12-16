// Substitute only providers. The caller and its ordering come verbatim
// from clipboard.rs. Opaque values make each provider loan recognizable.
use std::cell::RefCell;
use std::path::{Path, PathBuf};
type Result<T> = std::result::Result<T, String>;
thread_local! {
    static CALLS:RefCell<Vec<(u32,String)>>=RefCell::new(Vec::new());
    static FAIL:RefCell<u32>=RefCell::new(0);
}
fn push(step: u32, value: String) -> Result<()> {
    CALLS.with(|c| c.borrow_mut().push((step, value)));
    if FAIL.with(|f| *f.borrow() == step) {
        return Err(format!("fail{step}"));
    }
    Ok(())
}
fn root() -> PathBuf {
    PathBuf::from("$root")
}
fn strings(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| s.to_string()).collect()
}
mod exact_pkg_clipboard {
    pub fn schema() {}
}
mod exact_module_schema {
    pub mod codegen {
        pub struct Generated {
            pub content: String,
        }
        pub fn generate_swift6(
            _: &(),
            slice: &str,
            alias: &str,
        ) -> super::super::Result<Generated> {
            super::super::push(1, format!("{slice}\n{alias}\n"))?;
            Ok(Generated {
                content: "swift".into(),
            })
        }
    }
}
mod fs {
    use super::*;
    pub fn write(p: &Path, s: String) -> Result<()> {
        assert_eq!(s, "swift");
        push(2, p.strip_prefix("$build").unwrap().display().to_string())
    }
}
mod native_views {
    pub mod reuse {
        use super::super::*;
        pub fn cache_flags(_: &Path) -> Result<Vec<String>> {
            push(3, String::new())?;
            Ok(vec!["$flags".into()])
        }
        pub fn sdk_directory(_: &Path, module: &str, args: &mut Vec<String>) -> Result<PathBuf> {
            push(5, module.into())?;
            args.extend(["-I".into(), "$module".into()]);
            Ok(PathBuf::from("$module"))
        }
    }
}
fn run_swift(cmd: &[String], _: &Path) -> Result<()> {
    let step = if cmd[7] == "ExactModules" { 4 } else { 6 };
    let mut lines = cmd.to_vec();
    // The template interpolates an empty list when reuse is off.
    if !lines.contains(&"$flags".to_string()) {
        lines.insert(21, "$flags".into());
        if step == 6 {
            lines[20] = lines[20].replace("$build/", "$module/");
        }
    }
    push(step, lines.join("\n") + "\n")
}

fn main() {
    for reuse in [false, true] {
        for fail in [0, 1, 2, 3, 4, 5, 6] {
            FAIL.with(|f| *f.borrow_mut() = fail);
            let (mut a, mut b) = (vec![], vec![]);
            let r = attach(
                Path::new("$build"),
                "$sdk",
                "$triple",
                Path::new("$cache"),
                &mut a,
                reuse.then_some(&mut b),
            );
            let mut calls = CALLS.with(|c| std::mem::take(&mut *c.borrow_mut()));
            if reuse && calls.iter().any(|c| c.0 == 5) && fail != 5 {
                assert_eq!(a.drain(..2).collect::<Vec<_>>(), ["-I", "$module"]);
            }
            if r.is_ok() {
                if reuse {
                    a.push("$link".into());
                    a.extend(b);
                }
                calls.push((if reuse { 8 } else { 7 }, a.join("\n") + "\n"));
            } else {
                assert!(a.is_empty() && b.is_empty());
            }
            let mut prev = 0;
            for (step, s) in calls {
                println!("98\t{prev}\t{}\t\"{step}\"\t{s:?}", reuse as u32);
                prev = step;
            }
            println!(
                "99\t{prev}\t{}\t\"{}\"\t\"\"",
                reuse as u32,
                r.is_ok() as u32
            );
        }
    }
}
