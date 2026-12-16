// Link the same cache and observation adapter with an optional early return
// in a scratch copy of each generated binding. Never use it in the SDK.
#![allow(dead_code)]
extern crate self as session_bindings;
include!(concat!(env!("TMPDIR"), "/probe_bindings.rs"));
include!(concat!(env!("TMPDIR"), "/fixtures.rs"));

mod cache {
    include!(concat!(env!("TMPDIR"), "/probe_cache.rs"));
    pub fn tick(s: &SessionCache) -> u64 {
        s.file_load().state.before
    }
}
mod session {
    use std::collections::BTreeMap;
    use std::path::{Path, PathBuf};
    use std::sync::Arc;
    include!("adapter/views.rs");
    pub fn check() {
        let mut state = k::cli_compile_session_new(0, 0).unwrap();
        let updated = replace_view(&mut state, &[0, 1, 2, 3], b"abx");
        assert_eq!(updated.get(Path::new("a"), Path::new("a")), Some("x"));
        assert_eq!(updated.get(Path::new("b"), Path::new("b")), Some("x"));
        let mut watch = Observations::default();
        let frame = watch.begin();
        for name in ["z", "a", "z"] {
            watch.record(Path::new(name));
        }
        assert_eq!(watch.finish(frame), ["a", "z"].map(PathBuf::from));
        let (a, b, z) = (Path::new("a"), Path::new("b"), Path::new("z"));
        let mut overlays = Overlays::default();
        overlays.put(z, z, "last");
        overlays.put(b, a, "pair");
        overlays.put(a, a, "first");
        assert_eq!(overlays.get(b, a), Some("first"));
        assert_eq!(overlays.get(b, z), Some("last"));
        assert_eq!(overlays.get(b, b), Some("pair"));
        assert_eq!(overlays.pairs().count(), 3);
        let mut staged = overlays.snapshot();
        assert_eq!(staged.get(b, b), Some("pair"));
        staged.clear();
        assert_eq!(staged.get(a, a), None);
        assert_eq!(overlays.get(b, b), Some("pair"));
        let map = BTreeMap::from([
            (PathBuf::from("a"), Arc::from("raw")),
            (PathBuf::from("b"), Arc::from("canonical")),
        ]);
        assert_eq!(
            lookup(&map, Path::new("a"), Path::new("b")),
            Some("canonical")
        );
    }
}
mod keys {
    use std::path::{Path, PathBuf};
    use std::{fs, io};
    include!("adapter/keys.rs");

    pub fn check() {
        let dir = std::env::current_dir().unwrap();
        let relative = Path::new("session.lsrk");
        assert!(design_matches(relative, relative, true));
        assert!(!design_matches(relative, Path::new("other"), false));
        let owner = k::cli_owner_new().unwrap();
        assert_eq!(k::cli_cx_cache_loan(&owner, true).unwrap(), 2);
        assert_eq!(
            k::cli_cx_policy_root(&k::cli_cx_empty().unwrap(), 0).unwrap(),
            u32::MAX
        );
        assert_eq!(contract_key(relative), dir.join(relative));
        assert_eq!(design_key(relative), dir.join(relative));
        let absent = Path::new("./no-fixture.contract");
        assert!(!absent.exists());
        assert_eq!(contract_key(absent), dir.join(absent));
        assert_eq!(design_key(absent), dir.join(absent));
        // A regular file cannot be treated as an absent leaf.
        assert!(missing_file_key(relative).is_none());
        assert!(equal(relative, Path::new("session.lsrk/.")));
        assert!(!equal(relative, absent));
        assert_eq!(
            missing_file_key(Path::new("no-fixture.contract")),
            Some(dir.join("no-fixture.contract"))
        );
        assert_eq!(
            design_key(Path::new("no-fixture.contract")),
            Path::new("no-fixture.contract")
        );
        assert_eq!(k::cli_missing_file_key(false, true, 0).unwrap(), u32::MAX);
    }
}

fn main() {
    std::panic::set_hook(Box::new(|info| {
        eprintln!("adapter check failed: {info}");
        std::process::exit(9)
    }));
    session::check();
    staged_requests();
    retention::check();
    keys::check();
    let mut s = cache::SessionCache::default();
    let file = std::path::Path::new("app.contract");
    for i in 0..2 {
        let mut load = s.file_load();
        assert!(s.parse_unit(&mut load, file, OVERLAY_A, i).is_ok());
        assert!(s.parse_design(PIN).is_ok());
        assert_eq!(
            s.intern_data_bytes(file, DATA_A.as_bytes().to_vec())
                .unwrap()
                .as_ref(),
            DATA_A
        );
    }
    assert_eq!(cache::tick(&s), 6);
    let a = s.stats();
    assert_eq!(
        [
            a.file_misses,
            a.file_hits,
            a.design_misses,
            a.design_hits,
            a.data_misses,
            a.data_hits
        ],
        [1; 6]
    );
    let other = std::path::Path::new("other.contract");
    s.intern_data_bytes(other, DATA_A.as_bytes().to_vec())
        .unwrap();
    assert_eq!(s.stats().data_misses, 2);
    s.reset_stats();
    assert_eq!(s.stats(), cache::CacheStats::default());
    s.clear();
    assert!(s.parse_design(PIN).is_ok());
    assert_eq!(s.stats().design_misses, 1);
}

mod retention {
    include!(concat!(env!("TMPDIR"), "/probe_retention.rs"));
    struct Cell {
        state: k::CliCompileSession,
        retained: [Option<Kept>; 1],
    }
    include!(concat!(env!("TMPDIR"), "/probe_kept.rs"));
    pub fn check() {
        let file = contract_syntax::parse_source_partial_raw(super::OVERLAY_A, 0)
            .ok()
            .unwrap();
        let checked = contract_types::check(&file, |_| false).ok().unwrap();
        let mut run = RetentionState::new(None, StopMode::RetentionOnly, 7);
        assert_eq!(run.state.stop, 2);
        run.keep(&file, &None, false, checked);
        assert_eq!(run.kept.as_ref().unwrap().row.types, 8);
        let foreign = file.clone();
        run.keep(
            &file,
            &None,
            false,
            contract_types::check(&foreign, |_| false).ok().unwrap(),
        );
        assert_eq!(run.kept.as_ref().unwrap().row.types, 8);
        run.state.keep = 0;
        run.keep(
            &file,
            &None,
            false,
            contract_types::check(&file, |_| false).ok().unwrap(),
        );
        assert_eq!(run.kept.as_ref().unwrap().row.types, 8);
        assert_eq!(run.generation, 10);
        let mut cell = Cell {
            state: k::cli_compile_session_new(0, 0).unwrap(),
            retained: [None],
        };
        assert_eq!(
            k::cli_compile_session_retained_mut(&mut cell.state, 0).unwrap(),
            u32::MAX
        );
        assert!(cell.retained().is_none());
        *cell.retained_mut() = run.kept;
        assert_eq!(cell.retained().unwrap().file, cleared(&file));
        let mut verify = RetentionState::new(cell.retained_mut().take(), StopMode::FirstRefusal, 0);
        assert!(cell.retained().is_none());
        assert_eq!(verify.state.stop, 1);
        assert!(verify.reuse(&file, &None, true).is_none());
        let (types, expanded) = verify.reuse(&file, &None, false).unwrap();
        assert!(verify.verify((&types, &expanded), (&types, &expanded)));
        assert!(verify.reuse(&file, &None, false).is_none());
        verify.keep(
            &file,
            &None,
            true,
            contract_types::check(&file, |_| false).ok().unwrap(),
        );
        assert_eq!(verify.kept.as_ref().unwrap().row.types, 9);
        assert_eq!(verify.kept.as_ref().unwrap().row.mapped, 1);
        verify.refused_fresh();
        assert_eq!(verify.state.stale, 1);
        let paths = ["z", "a", "z"].map(PathBuf::from);
        verify.keep_paths(&paths);
        assert_eq!(verify.paths.ordered(), paths);
        verify.keep_paths(&[]);
        assert!(verify.paths.ordered().is_empty());
    }
}

// Generated fragments in build.py and session_stage.py call these bindings.
// Check them independently of the adapters included above.
fn staged_requests() {
    use ffi as k;
    let mut cx = k::cli_cx_empty().unwrap();
    assert_eq!(cx.verification_entry, u32::MAX);
    cx.verification_entry = 8;
    assert!(k::cli_cx_is_verification_edit(&cx, 8).unwrap());
    assert!(k::cli_retention_surfaces(1).unwrap());
    let offer = k::CliRetentionState {
        offered: 5,
        kept: 9,
        ..Default::default()
    };
    assert_eq!(k::cli_return_loan(&offer).unwrap(), 5);
    assert_eq!(k::cli_retention_finish(&offer, 0, 0, 0, 0).unwrap().kept, 9);
    assert_eq!(
        k::cli_retention_result(&Default::default(), 0)
            .unwrap()
            .first,
        u32::MAX
    );
    assert!(k::cli_verifying(0).unwrap());
    for (start, flags) in [
        (
            k::cli_compile_session_compile_path_all as fn(&mut k::CliRequest, u32, bool) -> _,
            1,
        ),
        (k::cli_compile_session_compile_path_mapped_with_omissions, 1),
        (
            k::cli_compile_session_compile_path_mapped_with_omissions_and_warnings,
            3,
        ),
    ] {
        let mut req = k::CliRequest::default();
        assert_eq!(start(&mut req, 0, true).unwrap(), 4);
        assert_eq!(req.flags, flags);
    }
    let mut req = k::CliRequest::default();
    assert_eq!(
        k::cli_compile_session_check_target(&mut req, 0, b"android").unwrap(),
        4
    );
    assert_eq!(req.flags, 3);
    for (path, answer) in [("ok", 41), ("no", 42)] {
        use std::sync::atomic::Ordering::SeqCst;
        GRAPH_CALLS.store(0, SeqCst);
        let actual = if std::env::args().nth(1).as_deref() == Some("early_graph")
            && std::env::args().nth(2).as_deref() == Some(path)
        {
            GraphSession.early_graph(Path::new(path))
        } else {
            GraphSession.source_graph(Path::new(path))
        };
        assert_eq!(actual, answer);
        assert_eq!(
            GRAPH_CALLS.load(SeqCst),
            3,
            "missing graph binding on {path}"
        );
    }
    for start in [
        k::cli_compile_session_compile_path as fn(&mut k::CliRequest, u32) -> _,
        k::cli_compile_session_compile_path_for_build,
        k::cli_compile_session_compile_path_mapped,
        k::cli_compile_session_compile_path_ported,
        k::cli_compile_session_compile_path_ported_for_target,
        k::cli_compile_session_edit_design_token,
        k::cli_compile_session_editor_symbols_json,
        k::cli_compile_session_params_of,
        k::cli_compile_session_retention_build,
        k::cli_compile_session_source_graph_base,
        k::cli_compile_session_symbols_json,
        k::cli_compile_session_check_path_source,
    ] {
        assert_eq!(start(&mut k::CliRequest::default(), 0).unwrap(), 4);
    }
    let mut request = k::CliRequest::default();
    assert_eq!(
        k::cli_compile_session_check_path_reusing(&mut request, 0, 1).unwrap(),
        4
    );
    let mut session = k::cli_compile_session_new(7, 0).unwrap();
    assert_eq!(session.cache, 7);
    assert_eq!(
        k::cli_compile_session_workspace_policy(&session).unwrap(),
        u32::MAX
    );
    assert_eq!(
        k::cli_compile_session_set_workspace_policy(&mut session, 0).unwrap(),
        u32::MAX
    );
    assert!(k::cli_scope_clear(&mut session).unwrap());
    assert!(k::cli_scope_design(&mut session, true).unwrap());
    let mut active = k::CliActivePolicy::default();
    let mut call = k::cli_scope_open(
        &mut session,
        &Default::default(),
        true,
        &request,
        &mut active,
    )
    .unwrap();
    assert!(call.open);
    let reply = k::CliCompletion {
        sequence: request.sequence,
        ..Default::default()
    };
    assert_eq!(
        k::cli_scope_finish(&mut call, &mut session, &active, &reply)
            .unwrap()
            .progress,
        1
    );
    assert!(!call.open);
    let mut turn = k::cli_driver_start(3, true).unwrap();
    assert_eq!(turn.stage, 10);
    assert!(k::cli_driver_step(&mut turn, 10, 0, false).unwrap());
    assert_eq!(turn.stage, 11);
    assert_eq!(k::cli_driver_error(0).unwrap(), u32::MAX);
}

use ffi as k;
use std::path::Path;
static GRAPH_CALLS: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
type SourceGraph = u32;
struct GraphSession;
struct GraphBase;
impl GraphBase {
    fn tail(self) -> SourceGraph {
        41
    }
}
impl GraphSession {
    fn source_graph_base(&mut self, path: &Path) -> Result<GraphBase, SourceGraph> {
        if path == Path::new("ok") {
            Ok(GraphBase)
        } else {
            Err(42)
        }
    }
}
include!(concat!(env!("TMPDIR"), "/probe_graph.rs"));
