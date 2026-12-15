// Link the same cache and observation adapter with an optional early return
// in a scratch copy of each generated binding. Never use it in the SDK.
#![allow(dead_code)]
extern crate self as session_bindings;
include!(concat!(env!("TMPDIR"), "/probe_bindings.rs"));
include!(concat!(env!("TMPDIR"), "/fixtures.rs"));

mod cache {
    include!(concat!(env!("TMPDIR"), "/probe_cache.rs"));
}
mod views {
    use std::collections::BTreeMap;
    use std::path::{Path, PathBuf};
    use std::sync::Arc;
    include!("adapter/views.rs");
    pub fn check() {
        let sorted = observe(["z", "a", "z"].map(PathBuf::from).to_vec());
        assert_eq!(sorted, ["a", "z"].map(PathBuf::from));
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
        assert_eq!(contract_key(relative), dir.join(relative));
        assert_eq!(design_key(relative), dir.join(relative));
        let absent = Path::new("./no-fixture.contract");
        assert!(!absent.exists());
        assert_eq!(contract_key(absent), dir.join(absent));
        assert_eq!(design_key(absent), dir.join(absent));
        // A regular file cannot be treated as an absent leaf.
        assert!(missing_file_key(relative).is_none());
        assert_eq!(k::cli_missing_file_key(false, true, 0).unwrap(), u32::MAX);
    }
}

fn main() {
    std::panic::set_hook(Box::new(|info| {
        eprintln!("adapter check failed: {info}");
        std::process::exit(9)
    }));
    views::check();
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
