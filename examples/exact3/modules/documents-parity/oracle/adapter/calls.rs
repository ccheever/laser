// These tests also run on the original Rust crate, where every one must fail.
use super::*;
std::thread_local! {
    static WATCH: std::cell::Cell<Option<&'static str>> = const { std::cell::Cell::new(None) };
}
pub fn hit(name: &'static str) {
    WATCH.with(|w| {
        if w.get() == Some(name) {
            w.set(None);
        }
    });
}
macro_rules! check {
    ($test:ident,$name:literal,$expr:expr) => {
        #[test]
        fn $test() {
            WATCH.with(|w| w.set(Some($name)));
            let _ = $expr;
            assert!(
                WATCH.with(|w| w.get().is_none()),
                "missing K call {}",
                $name
            );
        }
    };
}
fn path(tag: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("calls-{}-{tag}", std::process::id()))
}
fn store() -> CrossPlatformKeptStore {
    CrossPlatformKeptStore::open(path("empty")).unwrap()
}
fn stream() -> StreamingMultipartReader {
    StreamingMultipartReader::new("x", vec![]).unwrap()
}
check!(
    saf,
    "doc_saf",
    validate_android_saf_uri("content://a/document/b")
);
check!(write, "doc_write", {
    let p = path("write");
    atomic_write_synced(&p, b"x").unwrap();
    std::fs::remove_file(p).unwrap()
});
check!(open, "doc_open", store());
check!(len, "doc_count", {
    let s = store();
    WATCH.with(|w| w.set(Some("doc_count")));
    s.len()
});
check!(is_empty, "doc_count", {
    let s = store();
    WATCH.with(|w| w.set(Some("doc_count")));
    s.is_empty()
});
check!(get, "doc_get", store().get(1).is_none());
check!(keep, "doc_keep", {
    let p = path("keep");
    CrossPlatformKeptStore::open(&p)
        .unwrap()
        .keep(
            "x",
            false,
            KeptDocumentIdentity::Posix {
                device: 1,
                inode: 2,
            },
        )
        .unwrap();
    std::fs::remove_file(p).unwrap()
});
check!(new, "doc_boundary", stream());
check!(header, "doc_header", {
    let s = stream();
    WATCH.with(|w| w.set(Some("doc_header")));
    s.content_type_header()
});
check!(
    read,
    "doc_read",
    std::io::Read::read(&mut stream(), &mut [0; 32])
);
