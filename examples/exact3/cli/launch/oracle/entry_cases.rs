// Compile both launchers with identical stand-ins at the provider boundary.
// Every observable effect of those providers is a line on stdout.
#![allow(unused, dead_code)]
extern crate self as exact_toolchain;
use std::{
    env,
    path::{Path, PathBuf},
};
pub type Result<T> = std::result::Result<T, Refusal>;
pub struct Refusal {
    pub code: &'static str,
    reason: String,
}
impl Refusal {
    pub fn new(code: &'static str, s: impl ToString) -> Self {
        Self {
            code,
            reason: s.to_string(),
        }
    }
}
impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.reason)
    }
}
#[derive(Debug, PartialEq)]
pub enum Use {
    Hostless,
    WebBuild,
    Browser,
}
pub fn manifest(path: &Path) -> Result<()> {
    println!("manifest {path:?}");
    if env::var_os("ERROR").is_some() {
        Err(Refusal::new("manifest", "failed"))
    } else {
        Ok(())
    }
}
pub fn install_core_parts(root: &Path, _: &(), usage: Use, app: &Path) -> Result<()> {
    println!("install {usage:?} {app:?}");
    if env::var_os("BAD_INSTALL").is_some() {
        Err(Refusal::new("install", "rejected"))
    } else {
        Ok(())
    }
}
mod session {
    pub fn main() {
        println!("session")
    }
}
mod dev_preflight {
    pub fn main() {
        println!("preflight")
    }
}
mod tui {
    pub fn main() {
        println!("tui")
    }
}
mod static_web {
    pub fn main() {
        println!("static")
    }
    pub fn parse(s: &[String]) -> Result<(), ()> {
        println!("web {s:?}");
        if s.len() >= 4 {
            Ok(())
        } else {
            Err(())
        }
    }
}

mod launcher {
    use super::*;
    pub use exact_cli::{grammar, internal, parse, VERSION};
    pub fn main(raw: Vec<std::ffi::OsString>) -> i32 {
        println!("cli {raw:?}");
        0
    }
    pub fn emit(
        e: &exact_op::Envelope,
        json: bool,
        _: &mut dyn std::io::Write,
        _: &mut dyn std::io::Write,
    ) -> i32 {
        println!("refusal {json} {}", serde_json::to_string(e).unwrap());
        e.exit_code
    }
    #[cfg(adapted)]
    pub mod launch_abi {
        include!("abi/manual.rs");
        pub fn native(args: &[std::ffi::OsString]) -> (Vec<String>, bool, bool) {
            let mut words = vec!["exact".to_string()];
            words.extend(args.iter().map(|s| s.to_string_lossy().into_owned()));
            (
                words,
                args.iter().all(|a| a.to_str().is_some()),
                args.iter().any(|a| a == "--json"),
            )
        }
        include!("test_line.rs");
        pub fn refused(
            req: Option<&exact_op::Request>,
            argv: Vec<String>,
            d: exact_diag::Diagnostic,
        ) -> exact_op::Envelope {
            let input = req.map(|r| r.input()).unwrap_or(serde_json::Value::Null);
            exact_op::Envelope::new(
                req.map(|r| r.verb),
                exact_op::Outcome::refused(vec![d]),
                exact_op::Receipt {
                    tool: "exact".to_string(),
                    version: exact_cli::VERSION.to_string(),
                    argv,
                    input,
                    elapsed_ms: 0,
                },
                false,
            )
        }
    }
}
mod driver {
    use crate::{dev_preflight, launcher as exact_cli, session, static_web, tui};
    #[cfg(adapted)]
    include!("new.rs");
    #[cfg(not(adapted))]
    include!("stock.rs");
    pub fn drive() {
        main()
    }
}
fn main() {
    driver::drive()
}
