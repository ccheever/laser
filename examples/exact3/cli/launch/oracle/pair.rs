// Both processes use the same test carrier. Keep the CLI's session,
// dev-preflight and tui source text unchanged in the stock process.
#![allow(dead_code, unused_variables)]
extern crate self as exact_cli;
extern crate self as exact_session;
extern crate self as exact_session_host_engine;
extern crate self as exact_session_ios;
extern crate self as exact_session_verify;
extern crate self as exact_session_web;
use std::{env, path::Path, sync::Arc};
#[cfg(adapted)]
pub mod launch_abi {
    include!("abi/manual.rs");
}
#[cfg(adapted)]
mod delegate;
#[cfg(not(adapted))]
mod dev_preflight;
mod session;
#[cfg(not(adapted))]
mod tui;

pub struct Interim;
pub struct Web;
pub struct Ios;
macro_rules! carrier {
    ($t:ty, $f:ident) => {
        impl $t {
            pub fn $f(_: &Path, _: &Path) -> Result<Self, String> {
                Ok(Self)
            }
        }
    };
}
carrier!(Interim, launch);
carrier!(Web, launch_at);
carrier!(Ios, launch_at);
type Launch<T> = Arc<dyn Fn(&Path, &Path) -> Result<Box<T>, String>>;
#[derive(Default)]
pub struct Hosts(Vec<String>);
impl Hosts {
    pub fn carrier_with_candidate_style(mut self, name: &str, _: Launch<Interim>) -> Self {
        self.0.push(format!("candidate {name}"));
        self
    }
    pub fn carrier_with_in_place_style(mut self, name: &str, _: Launch<Web>) -> Self {
        self.0.push(format!("in-place {name}"));
        self
    }
    pub fn carrier_with_staged_style(mut self, name: &str, _: Launch<Ios>) -> Self {
        self.0.push(format!("staged {name}"));
        self
    }
}
pub type Verifier = Arc<dyn Fn()>;
pub fn served() {}
pub fn built_carrier() {}
pub enum Started {
    New(Handle),
    Attached,
}
pub struct Handle;
impl Handle {
    pub fn join(self) {
        eprintln!("join")
    }
}
pub fn start_app_verifying(
    dir: &Path,
    app: &Path,
    hosts: Hosts,
    _: (),
    verify: Option<Verifier>,
) -> Result<Started, String> {
    eprintln!("{app:?} {dir:?} {:?}", hosts.0);
    assert!(verify.is_some());
    match env::var("ANSWER").unwrap().as_str() {
        "new" => Ok(Started::New(Handle)),
        "attach" => Ok(Started::Attached),
        error => Err(error.into()),
    }
}
fn main() {
    let mut argv = env::args();
    let path = argv.next().unwrap();
    if !path.ends_with("/driver") {
        println!("{path} {:?}", argv.collect::<Vec<_>>());
        std::process::exit(37)
    }
    let mode = argv.next().unwrap();
    if mode == "--session" {
        return session::main();
    }
    #[cfg(adapted)]
    delegate::run(mode == "tui");
    #[cfg(not(adapted))]
    if mode == "tui" {
        tui::main()
    } else {
        dev_preflight::main()
    }
}
