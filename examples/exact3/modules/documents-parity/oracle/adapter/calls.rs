// Scratch integration tests only. Arm after setup and consume exactly one
// successful ABI return on the current test thread.
use super::*;
std::thread_local! {
    static WATCH: std::cell::Cell<Option<&'static str>> = const { std::cell::Cell::new(None) };
}
pub fn hit(name: &'static str) -> bool {
    WATCH.with(|w| {
        if w.get() != Some(name) {
            return false;
        }
        w.set(None);
        true
    })
}
fn probe<T: std::fmt::Debug + PartialEq>(name: &'static str, run: impl Fn(&dyn Fn()) -> T) {
    let ordinary = run(&|| {});
    let changed = run(&|| WATCH.with(|w| w.set(Some(name))));
    assert!(WATCH.with(|w| w.get().is_none()), "missing K call {}", name);
    assert_ne!(ordinary, changed, "ignored K result {}", name);
}
macro_rules! check {
    ($test:ident,$name:literal,$expr:expr) => {
        #[test]
        fn $test() {
            probe($name, |arm| {
                arm();
                $expr
            })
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
    validate_android_saf_uri("content://a.documents/document/b")
);
check!(write, "doc_write", {
    let p = path("write");
    atomic_write_synced(&p, b"x").unwrap();
    let bytes = std::fs::read(&p).ok();
    if bytes.is_some() {
        std::fs::remove_file(p).unwrap()
    }
    bytes
});
check!(
    open,
    "doc_open",
    CrossPlatformKeptStore::open(path("empty")).is_ok()
);
#[test]
fn len() {
    probe("doc_count", |arm| {
        let s = store();
        arm();
        s.len()
    })
}
#[test]
fn is_empty() {
    probe("doc_count", |arm| {
        let s = store();
        arm();
        s.is_empty()
    })
}
#[test]
fn get() {
    probe("doc_get", |arm| {
        let p = path("get");
        let mut s = CrossPlatformKeptStore::open(&p).unwrap();
        s.keep(
            "x",
            false,
            KeptDocumentIdentity::Posix {
                device: 1,
                inode: 2,
            },
        )
        .unwrap();
        std::fs::remove_file(p).unwrap();
        arm();
        s.get(1).is_some()
    })
}
check!(keep, "doc_keep_mode", {
    let p = path("keep");
    let result = CrossPlatformKeptStore::open(&p).unwrap().keep(
        "x",
        false,
        KeptDocumentIdentity::Posix {
            device: 1,
            inode: 2,
        },
    );
    if p.exists() {
        std::fs::remove_file(p).unwrap()
    }
    result
});
check!(
    new,
    "doc_boundary",
    StreamingMultipartReader::new("x", vec![]).is_ok()
);
#[test]
fn header() {
    probe("doc_header", |arm| {
        let s = stream();
        arm();
        s.content_type_header()
    })
}
check!(
    read,
    "doc_read",
    std::io::Read::read(&mut stream(), &mut [0; 32]).unwrap()
);

check!(
    protection,
    "doc_protection_tag",
    serde_json::from_str::<FileProtectionClass>(r#""complete""#).unwrap()
);

check!(
    identity_input,
    "doc_key",
    serde_json::from_str::<KeptDocumentIdentity>(r#"{"Posix":{"device":3,"inode":7}}"#).is_ok()
);
check!(
    identity_output,
    "doc_variant",
    serde_json::to_vec(&KeptDocumentIdentity::Posix {
        device: 3,
        inode: 7
    })
    .unwrap()
);
check!(
    policy_fields,
    "doc_fields",
    serde_json::from_str::<FileStoragePolicy>(
        r#"{"ios_protection":"none","exclude_from_icloud_backup":true}"#
    )
    .is_ok()
);
check!(entry_fields,"doc_fields",
    serde_json::from_str::<KeptDocumentEntry>(r#"{"doc_number":1,"display_name":"n","read_write":false,"identity":{"LinuxXdgPortal":{"portal_doc_id":"d"}}}"#).is_ok());
check!(
    entry_error,
    "doc_serde_expect",
    serde_json::from_str::<KeptDocumentEntry>("[]")
        .unwrap_err()
        .to_string()
);
check!(
    protection_output,
    "doc_variant",
    serde_json::to_vec(&FileProtectionClass::Complete).unwrap()
);

#[test]
fn frame_selection() {
    probe("doc_frame", |arm| {
        let mut s = StreamingMultipartReader::new(
            "b",
            vec![MultipartPart::Text {
                name: "n".into(),
                value: "x".into(),
            }],
        )
        .unwrap();
        arm();
        std::io::Read::read(&mut s, &mut [0; 128]).unwrap()
    })
}
#[test]
fn retain_view() {
    probe("doc_view_change", |arm| {
        let p = path("retain");
        let mut s = CrossPlatformKeptStore::open(&p).unwrap();
        let id = KeptDocumentIdentity::Posix {
            device: 2,
            inode: 1,
        };
        s.keep("a", true, id.clone()).unwrap();
        assert_eq!(s.get(1).unwrap().display_name, "a");
        arm();
        s.keep("b", true, id).unwrap();
        let name = s.get(2).unwrap().display_name.clone();
        std::fs::remove_file(p).unwrap();
        name
    })
}
