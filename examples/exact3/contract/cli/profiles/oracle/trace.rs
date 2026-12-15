// Observe the pinned driver functions with a refusal injected at each
// callback, including the second manifest lookup and the loaded route.
use contract::CompileError;
use contract_lower::{CaptureSites, Profile};
use contract_syntax::{File, Span};
use std::{cell::RefCell, path::Path};
type Plan = ();
type SourceMap = ();
thread_local! { static TRACE: RefCell<(usize,Vec<u8>)> = RefCell::new((0,vec![])); }
fn call(op: u8) -> Result<(), CompileError> {
    TRACE.with(|state| {
        let mut state = state.borrow_mut();
        state.1.push(op);
        if state.0 != state.1.len() {
            return Ok(());
        }
        Err(CompileError {
            pass: "watch",
            id: "injected".into(),
            message: op.to_string(),
            span: Span::default(),
            file: None,
            related: Box::default(),
        })
    })
}
mod manifest {
    pub struct WatchEntry {
        pub source: String,
        pub component: String,
    }
}
fn read_source(path: &Path) -> Result<String, CompileError> {
    assert_eq!(path, Path::new("app/sub/watch.contract"));
    call(21)?;
    Ok("component Root\n  view\n    text \"hi\"\n".to_owned())
}
fn app_root(path: &Path) -> Result<(), Vec<CompileError>> {
    assert_eq!(path, Path::new("app/app.json"));
    call(22).map_err(|e| vec![e])
}
mod sources {
    use super::*;
    pub struct Sources;
    impl Sources {
        pub fn resolve(&self, e: CompileError) -> CompileError {
            e
        }
    }
    pub fn load(path: &Path, s: &str, _: &()) -> Result<(File, Sources), Vec<CompileError>> {
        assert_eq!(path, Path::new("app/sub/watch.contract"));
        call(23).map_err(|e| vec![e])?;
        Ok((contract_syntax::parse(s).unwrap(), Sources))
    }
}
fn check(file: &File) -> Result<(), Vec<CompileError>> {
    call(24).map_err(|e| vec![e])?;
    contract::watch::check(file)
}
fn compile_loaded(
    path: &Path,
    _: &(),
    _: File,
    _: sources::Sources,
    capture: CaptureSites,
    flag: bool,
    profile: Profile,
    extra: Option<()>,
) -> Result<(Plan, Option<SourceMap>), Vec<CompileError>> {
    assert_eq!(path, Path::new("app/sub/watch.contract"));
    assert!(matches!(capture, CaptureSites::None | CaptureSites::Mapped));
    assert!(flag && matches!(profile, Profile::Web) && extra.is_none());
    call(25).map_err(|e| vec![e])?;
    Ok(((), None))
}
include!(concat!(env!("TMPDIR"), "/driver.rs"));
fn main() {
    let entry = manifest::WatchEntry {
        source: "sub/watch.contract".into(),
        component: "Root".into(),
    };
    let app = Path::new("app");
    for loaded in 0..=1 {
        for failure in 0..=6 - loaded * 3 {
            TRACE.with(|state| *state.borrow_mut() = (failure, vec![]));
            let r = if loaded == 0 {
                compile_watch(app, &entry)
            } else {
                compile_loaded_watch(
                    app,
                    &entry,
                    CaptureSites::Mapped,
                    contract_syntax::parse("component Root\n  view\n    text \"hi\"\n").unwrap(),
                    sources::Sources,
                )
                .map(|_| ())
            };
            let ops = TRACE.with(|state| state.borrow().1.clone());
            assert_eq!(r.is_err(), failure != 0);
            if let Err(errors) = r {
                assert_eq!(errors[0].message, ops.last().unwrap().to_string())
            }
            println!(
                "{loaded}\t{}\t{}",
                (failure != 0) as u8,
                ops.iter().map(|op| format!("{op:02x}")).collect::<String>()
            );
        }
    }
}
