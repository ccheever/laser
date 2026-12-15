// The same public operations run against the original crate and then the overlay.
use exact_documents_parity::*;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;

fn manifest(rows: &[KeptDocumentEntry], entries: &str) -> String {
    let next = rows.len() as u64 + 1;
    let mut h = Sha256::new();
    h.update(b"exact-kept-doc-v1\0");
    h.update(next.to_le_bytes());
    h.update(serde_json::to_vec(rows).unwrap());
    format!(
        r#"{{"version":1,"next_number":{next},"entries":{entries},"sha256":"{:x}"}}"#,
        h.finalize()
    )
}
fn probe(path: &Path, input: &str) {
    fs::write(path, input).unwrap();
    println!("{:?}", CrossPlatformKeptStore::open(path).map(|s| s.len()));
}
fn row(i: u64) -> KeptDocumentEntry {
    KeptDocumentEntry {
        doc_number: i,
        display_name: String::new(),
        read_write: false,
        identity: KeptDocumentIdentity::Posix {
            device: 0,
            inode: 0,
        },
    }
}
fn main() {
    let path = std::env::temp_dir().join(format!("store-audit-{}", std::process::id()));
    let _ = fs::remove_file(&path);
    let rows = [KeptDocumentEntry {
        doc_number: 1,
        display_name: "a".into(),
        read_write: false,
        identity: KeptDocumentIdentity::Posix {
            device: 1,
            inode: 2,
        },
    }];
    let canonical = serde_json::to_string(&rows).unwrap();
    for prefix in ["", r#""extra":1,"#, r#""WindowsNtfs":1,"#] {
        let entries = canonical.replace(r#""identity":{"#, &format!("\"identity\":{{{prefix}"));
        probe(&path, &manifest(&rows, &entries));
    }
    probe(&path, r#"{"ver":"\x","extra":true}"#);
    for count in [9, 10, 20, 40] {
        let rows = (1..=count).map(row).collect::<Vec<_>>();
        let compact = rows
            .iter()
            .map(|r| format!(r#"[{},"",false,{{"Posix":[0,0]}}]"#, r.doc_number))
            .collect::<Vec<_>>()
            .join(",");
        probe(&path, &manifest(&rows, &format!("[{compact}]")));
    }
    fs::remove_file(&path).unwrap();
    let mut store = CrossPlatformKeptStore::open(&path).unwrap();
    for _ in 0..43 {
        store.keep("", false, row(0).identity).unwrap();
    }
    let name = "a".repeat(3888);
    let url = store.keep(&name, false, row(0).identity).unwrap();
    let bytes = fs::read(&path).unwrap();
    println!("{} {} {:x}", url.len(), bytes.len(), Sha256::digest(&bytes));
    let reopened = CrossPlatformKeptStore::open(&path).unwrap();
    assert_eq!(reopened.get(44).unwrap().display_name, name);
    println!("{}", reopened.len());
    fs::remove_file(&path).unwrap();
}
