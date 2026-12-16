fn b(s: &[u8]) -> String {
    let bytes: String = s.iter().map(|c| format!("\\x{c:02x}")).collect();
    format!("b\"{bytes}\"")
}
fn case(name: &str, expr: String) {
    println!("@export_abi\npub fn test_{name}() -> bool:\n  facets no_gc, fuel\n  return {expr}\n");
}
use exact_documents_parity::*;
fn main() {
    println!(
        "fn doc_replay_body(edit cursor: Slice[u32],kinds: Slice[u8],blocks,size: u32,edit dst: Slice[u8]) -> bool:\n  facets no_gc, fuel\n  for j in 0..<blocks:\n    if doc_read(edit state: cursor,kinds: kinds,frame: b\"\",completed: false,n: 0,edit dst: dst)!=4294967296: return false\n    if doc_read(edit state: cursor,kinds: kinds,frame: b\"\",completed: true,n: size,edit dst: dst)!=as_u64(size): return false\n  return true"
    );
    store();
    stream();
    malformed();
    positional();
    audit();
    let e = serde_json::from_str::<KeptDocumentIdentity>(r#"{"LinuxXdgPortal":[]}"#)
        .unwrap_err()
        .to_string();
    let expected = e
        .strip_prefix("invalid length 0, expected ")
        .unwrap()
        .split(" at line")
        .next()
        .unwrap();
    start("one_field");
    println!("  var bytes: FixedArray[u8,96]=fixed_new()\n  let n=doc_serde_expect(kind: 11,sequence: true,edit dst: bytes.as_mut_slice())\n  return n=={} and bytes.as_slice().eq_at(0,{})\n",expected.len(),b(expected.as_bytes()));
    for (i, s) in [
        "content://com.android.contacts/contacts/1",
        "file:///etc/passwd",
        "content://com.android.externalstorage.documents/document/primary%3Anotes.txt",
        "content://com.android.externalstorage.documents/document/primary:demo.txt",
        "content://.documents/tree/",
        "content://a.documents/tree/../x",
        "content://a.documents/tree/\0",
        "content://a.documents/other/x",
        "content://a.documents",
        "content://.documents/document/",
        "content://x.documents/tree/end.",
        "content://x.documents/tree/..",
        "content://x/tree/a-long-name",
        "content://a.documenzz/tree/x",
        "wrongxxx://a.documents/tree/x",
        "",
    ]
    .into_iter()
    .enumerate()
    {
        let code = match validate_android_saf_uri(s) {
            Ok(t) => 1 + t as u32,
            Err(DocumentsError::InvalidSafUri(u)) => {
                assert_eq!(u, s);
                0
            }
            x => panic!("{x:?}"),
        };
        case(
            &format!("doc_saf{i}"),
            format!("doc_saf({})=={code}", b(s.as_bytes())),
        );
    }
}

use std::{
    fs,
    io::{self, Read},
};
fn start(name: &str) {
    println!("@export_abi\npub fn test_doc_{name}() -> bool:\n  facets no_gc, fuel");
}
fn store() {
    use KeptDocumentIdentity::*;
    let dir = std::env::temp_dir().join(format!("manifest-oracle-{}", std::process::id()));
    let file = dir.join("kept.json");
    let mut store = CrossPlatformKeptStore::open(&file).unwrap();
    let mut seed = 921u64;
    let mut rows = vec![
        (
            "report.pdf".to_string(),
            true,
            WindowsNtfs {
                volume_serial: 0xabcd1234,
                file_index: 98765432,
            },
        ),
        (
            "notes.txt".into(),
            true,
            AndroidSaf {
                persistable_uri:
                    "content://com.android.externalstorage.documents/document/primary%3Anotes.txt"
                        .into(),
                is_tree: false,
            },
        ),
        (
            "bad".into(),
            false,
            AndroidSaf {
                persistable_uri: "content://a.documents/tree/test".into(),
                is_tree: false,
            },
        ),
        (
            "bad".into(),
            false,
            LinuxXdgPortal {
                portal_doc_id: "zzz".into(),
            },
        ),
        (
            "bad".into(),
            false,
            AndroidSaf {
                persistable_uri: "file:///etc/passwd".into(),
                is_tree: false,
            },
        ),
        (
            "🐿\t\n\"\\\0".into(),
            false,
            LinuxXdgPortal {
                portal_doc_id: "ab-93-F".into(),
            },
        ),
    ];
    for i in 0..3 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        rows.push((
            format!("file{i}"),
            false,
            Posix {
                device: u64::MAX,
                inode: seed,
            },
        ));
    }
    start("keep");
    println!(
        "  var ix: FixedArray[u64,32]=fixed_new()\n  var blob: FixedArray[u8,2048]=fixed_new()\n  var dst: FixedArray[u8,2048]=fixed_new()\n  if doc_open(exists: false,s: b\"\",edit index: ix.as_mut_slice(),edit blob: blob.as_mut_slice(),edit text: dst.as_mut_slice())!=0: return false"
    );
    let mut relaunch = vec![];
    for (i, (name, rw, id)) in rows.into_iter().enumerate() {
        let result = store.keep(&name, rw, id.clone());
        let (tag, x, y, s) = match id {
            Posix { device, inode } => (0, device, inode, String::new()),
            WindowsNtfs {
                volume_serial,
                file_index,
            } => (1, volume_serial as u64, file_index, String::new()),
            AndroidSaf {
                persistable_uri,
                is_tree,
            } => (2, is_tree as u64, 0, persistable_uri),
            LinuxXdgPortal { portal_doc_id } => (3, 0, 0, portal_doc_id),
        };
        let (code, url) = match result {
            Ok(url) => (url.len() as u64, url),
            Err(DocumentsError::InvalidSafUri(reason)) => {
                ((if reason == s { 1u64 } else { 2 }) << 32, String::new())
            }
            Err(DocumentsError::InvalidPortalId(_)) => (3u64 << 32, String::new()),
            other => panic!("{other:?}"),
        };
        println!(
            "  if doc_keep(edit index: ix.as_mut_slice(),edit blob: blob.as_mut_slice(),name: {},rw: {rw},kind: {tag},a: {x},b: {y},id: {},edit url: dst.as_mut_slice())!={code}: return false",
            b(name.as_bytes()),
            b(s.as_bytes())
        );
        if !url.is_empty() {
            println!(
                "  if base_compare(a: dst.as_slice().take({}),b: {})!=0: return false",
                url.len(),
                b(url.as_bytes())
            );
        }
        let manifest = fs::read(&file).unwrap();
        if i == 1 || i == 8 {
            store = CrossPlatformKeptStore::open(&file).unwrap();
            relaunch.push((manifest.clone(), store.len()));
        }
        println!(
            "  if doc_count(ix.as_slice())!={}: return false",
            store.len()
        );
        if i < 2 || i == 8 {
            println!(
                "  if doc_save(index: ix.as_slice(),blob: blob.as_slice(),edit dst: dst.as_mut_slice())!={}: return false\n  if base_compare(a: dst.as_slice().take({}),b: {})!=0: return false",
                manifest.len(),
                manifest.len(),
                b(&manifest)
            );
        }
    }
    println!("  return true");
    for (i, (manifest, count)) in relaunch
        .into_iter()
        .chain([
            (
                br#"{"version":1,"next_number":2,"entries":[],"sha256":"0000"}"#.to_vec(),
                0,
            ),
            (b"{}".to_vec(), 0),
        ])
        .enumerate()
    {
        fs::write(&file, &manifest).unwrap();
        let code = match CrossPlatformKeptStore::open(&file) {
            Ok(s) => {
                assert_eq!(count, s.len());
                0
            }
            Err(DocumentsError::Io(s)) if s.contains("checksum") => 2,
            Err(_) => 1,
        };
        start(&format!("open{i}"));
        println!(
            "  var ix: FixedArray[u64,32]=fixed_new()\n  var blob: FixedArray[u8,2048]=fixed_new()\n  var dst: FixedArray[u8,2048]=fixed_new()\n  if doc_open(exists: true,s: {},edit index: ix.as_mut_slice(),edit blob: blob.as_mut_slice(),edit text: dst.as_mut_slice())!={code}: return false",
            b(&manifest)
        );
        if code == 0 {
            println!(
                "  if doc_count(ix.as_slice())!={count}: return false\n  if doc_find(index: ix.as_slice(), number: 999)!=4294967295: return false\n  if doc_find(index: ix.as_slice(), number: 2)!=1: return false\n  if doc_save(index: ix.as_slice(),blob: blob.as_slice(),edit dst: dst.as_mut_slice())!={}: return false\n  if base_compare(a: dst.as_slice().take({}),b: {})!=0: return false",
                manifest.len(),
                manifest.len(),
                b(&manifest)
            );
        }
        println!("  return true");
    }
    // A file obstructs mkdir. The in-memory row remains available.
    let mut failed = CrossPlatformKeptStore::open(file.join("child")).unwrap();
    assert!(
        failed
            .keep(
                "a",
                false,
                Posix {
                    device: 0,
                    inode: 0
                }
            )
            .is_err()
    );
    start("fail");
    println!(
        "  var ix: FixedArray[u64,8]=fixed_new()\n  var blob: FixedArray[u8,256]=fixed_new()\n  var dst: FixedArray[u8,64]=fixed_new()\n  if doc_open(exists: false,s: b\"\",edit index: ix.as_mut_slice(),edit blob: blob.as_mut_slice(),edit text: dst.as_mut_slice())!=0: return false\n  if doc_keep(edit index: ix.as_mut_slice(),edit blob: blob.as_mut_slice(),name: b\"a\",rw: false,kind: 0,a: 0,b: 0,id: b\"\",edit url: dst.as_mut_slice())!=8: return false\n  return doc_write(prev: 2,ok: false,unix: true)==0 and doc_count(ix.as_slice())=={} and doc_write(prev: 5,ok: false,unix: true)==10 and doc_write(prev: 7,ok: true,unix: true)==8",
        failed.len()
    );
    fs::remove_dir_all(dir).unwrap();
    use FileProtectionClass::*;
    for (i, c) in [
        Complete,
        CompleteUnlessOpen,
        CompleteUntilFirstUserAuthentication,
        None,
    ]
    .into_iter()
    .enumerate()
    {
        let wire = serde_json::to_vec(&FileStoragePolicy {
            ios_protection: c,
            exclude_from_icloud_backup: true,
        })
        .unwrap();
        start(&format!("policy{i}"));
        println!(
            "  var dst: FixedArray[u8,128]=fixed_new()\n  let n=doc_policy(tag: {i},excluded: true,edit dst: dst.as_mut_slice())\n  var scratch: FixedArray[u8,128]=fixed_new()\n  return doc_parse_policy(s: dst.as_slice().take(n),edit stack: scratch.as_mut_slice())=={i}+4 and base_compare(a: dst.as_slice().take(n),b: {})==0",
            b(&wire)
        );
    }
}
fn stream() {
    for (i, boundary) in [
        "".into(),
        "x\r".into(),
        "a\n".into(),
        "b".repeat(70),
        "b".repeat(71),
    ]
    .iter()
    .enumerate()
    {
        let ok = StreamingMultipartReader::new(boundary, vec![]).is_ok();
        case(
            &format!("doc_boundary{i}"),
            format!("doc_boundary({})=={ok}", b(boundary.as_bytes())),
        );
    }
    for large in [true, false] {
        let mut parts = vec![];
        let mut headers = vec![];
        if large {
            parts.push(MultipartPart::Text {
                name: "kind".into(),
                value: "archive".into(),
            });
            headers.push((0, "kind", "archive", ""));
        }
        let (boundary, name, file, mime, body): (_, _, _, _, Box<dyn Read + Send>) = if large {
            (
                "exact-boundary-70m",
                "file",
                "big.bin",
                "application/octet-stream",
                Box::new(io::repeat(b'A').take(70 * 1024 * 1024)),
            )
        } else {
            (
                "bnd",
                "f",
                "a.txt",
                "text/plain",
                Box::new(io::Cursor::new(b"hello")),
            )
        };
        headers.push((1, name, file, mime));
        parts.push(MultipartPart::Stream {
            name: name.into(),
            filename: file.into(),
            content_type: mime.into(),
            reader: body,
        });
        let mut form = StreamingMultipartReader::new(boundary, parts).unwrap();
        let kinds = if large { b(&[0, 1]) } else { b(&[1]) };
        start(if large { "large" } else { "small" });
        println!(
            "  var cursor: FixedArray[u32,3]=fixed_new()\n  var frame: FixedArray[u8,256]=fixed_new()\n  var dst: FixedArray[u8,16384]=fixed_new()\n  let ct=doc_header(kind: 3,boundary: b\"{boundary}\",name: b\"\",value: b\"\",mime: b\"\",edit dst: frame.as_mut_slice())\n  if base_compare(a: frame.as_slice().take(ct),b: {})!=0: return false",
            b(form.content_type_header().as_bytes())
        );
        let mut buf = [0; 16384];
        for (kind, n, v, m) in headers.into_iter().chain([(2, "", "", "")]) {
            if kind == 2 {
                let mut blocks = 0;
                loop {
                    let len = form.read(&mut buf).unwrap();
                    if &buf[..len] == b"\r\n" {
                        break;
                    }
                    assert_eq!(len, if large { 16384 } else { 5 });
                    blocks += 1;
                }
                let size = if large { 16384 } else { 5 };
                println!(
                    "  if not doc_replay_body(edit cursor: cursor.as_mut_slice(),kinds: {kinds},blocks: {blocks},size: {size},edit dst: dst.as_mut_slice()): return false\n  if doc_read(edit state: cursor.as_mut_slice(),kinds: {kinds},frame: b\"\",completed: true,n: 0,edit dst: dst.as_mut_slice())!=2: return false\n  if dst[0]!=13 or dst[1]!=10: return false"
                );
            }
            let len = form.read(&mut buf).unwrap();
            println!(
                "  let n{kind}=doc_header(kind: {kind},boundary: b\"{boundary}\",name: b\"{n}\",value: b\"{v}\",mime: b\"{m}\",edit dst: frame.as_mut_slice())\n  if doc_read(edit state: cursor.as_mut_slice(),kinds: {kinds},frame: frame.as_slice().take(n{kind}),completed: false,n: 0,edit dst: dst.as_mut_slice())!={len}: return false\n  if base_compare(a: dst.as_slice().take({len}),b: {})!=0: return false",
                b(&buf[..len])
            );
        }
        println!(
            "  return doc_read(edit state: cursor.as_mut_slice(),kinds: {kinds},frame: b\"\",completed: false,n: 0,edit dst: dst.as_mut_slice())=={}",
            form.read(&mut buf).unwrap()
        );
    }
}

fn malformed() {
    let file = std::env::temp_dir().join(format!("diagnostics-{}", std::process::id()));
    for (i, s) in [
        "",
        " ",
        "{}",
        "[]",
        "null",
        "{\"version\":-1}",
        "{\"version\":4294967296}",
        "{\"version\":1,\"next_number\":\"-1\"}",
        "{\"version\":1,\"entries\":{}}",
        "{\"entries\":false}",
        "{\"entries\":[false]}",
        "{\"entries\":[{\"doc_number\":0}]}",
        "{\"entries\":[{\"read_write\":0}]}",
        "{\"entries\":[{\"identity\":{}}]}",
        "{\"entries\":[{\"identity\":{\"Bad\":{}}}]}",
        "{\"entries\":[{\"identity\":{\"AndroidSaf\":{}}}]}",
        "{\"entries\":[{\"identity\":{\"Posix\":{\"inode\":1,\"device\":-2}}}]}",
        "{\"entries\":[{\"identity\":{\"WindowsNtfs\":{\"volume_serial\":null}}}]}",
        "{\"entries\":[{\"display_name\":0}]}",
        "{\"sha256\":null}",
        "{\"version\":true}",
        "{\"version\":1.5}",
        "{\"version\":{}}",
        "{\"entries\":[1]}",
        "[1,2]",
        r#"{"version":4294967295}"#,
        r#"{"entries":[{"read_write":true,"identity":{"LinuxXdgPortal":[]}}]}"#,
        r#"{"entries":[{"read_write":false,"identity":{"Posix":[0]}}]}"#,
        r#"{"entries":[{"display_name":"\uDBFF\n17"}]}"#,
        "{\"extra\":\"\x01\"}",
        r#"{"entries":[{"display_name":"\udc00"}]}"#,
        r#"{"ver":"\x","extra":true}"#,
        r#"{"entries":[{"display_name":"\udbff"}]}"#,
        r#"{"version":1,"next_number":2,"entries":[{"doc_number":1,"display_name":"a","read_write":false,"identity":{"extra":1,"Posix":{"device":1,"inode":2}}}],"sha256":"x"}"#,
        r#"{"version":01}"#,
        r#"{"version":1e0}"#,
        "not json",
        "oops",
        "{",
        "{x",
        "{\"version\":1}",
        "{\"version\":1,\"version\":1}",
        "{\"version\":1,",
        "{\"version\":1,}",
        "{\n  \"version\":1,\n  \"entries\":[]\n}",
        "{\"version\":1,\"next_number\":2,\"entries\":[],\"sha256\":\"0000\"}abc",
        "{\"version\":1,\"next_number\":2,\"entries\":[]}",
        "{\"version\":1,\"next_number\":2,\"sha256\":\"\"}",
    ]
    .into_iter()
    .enumerate()
    {
        fs::write(&file, s).unwrap();
        let Err(DocumentsError::Io(msg)) = CrossPlatformKeptStore::open(&file) else {
            panic!("accepted {s}")
        };
        start(&format!("malformed{i}"));
        println!(
            "  var ix: FixedArray[u64,8]=fixed_new()\n  var blob: FixedArray[u8,256]=fixed_new()\n  var dst: FixedArray[u8,256]=fixed_new()\n  let wire: Slice[u8]={}\n  if doc_open(exists: true,s: wire,edit index: ix.as_mut_slice(),edit blob: blob.as_mut_slice(),edit text: dst.as_mut_slice())!=1: return false\n  let n=doc_diagnostic(s: wire,edit dst: dst.as_mut_slice())\n  return base_compare(a: dst.as_slice().take(n),b: {})==0",
            b(s.as_bytes()),
            b(msg.as_bytes())
        );
    }
    fs::remove_file(&file).unwrap();
}

fn positional() {
    let file = std::env::temp_dir().join(format!("positional-{}", std::process::id()));
    CrossPlatformKeptStore::open(&file)
        .unwrap()
        .keep(
            "abc",
            false,
            KeptDocumentIdentity::Posix {
                device: 2,
                inode: 5,
            },
        )
        .unwrap();
    let wire = fs::read(&file).unwrap();
    let obj: serde_json::Value = serde_json::from_slice(&wire).unwrap();
    let sequence = serde_json::json!([1,2,[[1,"abc",false,{"Posix":[2,5]}]],obj["sha256"]]);
    let seq = serde_json::to_vec(&sequence).unwrap();
    fs::write(&file, &seq).unwrap();
    assert_eq!(CrossPlatformKeptStore::open(&file).unwrap().len(), 1);
    fs::remove_file(&file).unwrap();
    start("positional");
    println!(
        "  var ix: FixedArray[u64,8]=fixed_new()\n  var blob: FixedArray[u8,512]=fixed_new()\n  var dst: FixedArray[u8,512]=fixed_new()\n  if doc_open(exists: true,s: {},edit index: ix.as_mut_slice(),edit blob: blob.as_mut_slice(),edit text: dst.as_mut_slice())!=0: return false\n  let n=doc_save(index: ix.as_slice(),blob: blob.as_slice(),edit dst: dst.as_mut_slice())\n  return base_compare(a: dst.as_slice().take(n),b: {})==0",
        b(&seq),
        b(&wire)
    );
}

fn audit() {
    let path = std::env::temp_dir().join(format!("audit-manifest-{}", std::process::id()));
    let mut store = CrossPlatformKeptStore::open(&path).unwrap();
    for i in 0..48 {
        store
            .keep(
                "x",
                false,
                KeptDocumentIdentity::Posix {
                    device: 1,
                    inode: i,
                },
            )
            .unwrap();
    }
    let raw = fs::read_to_string(&path).unwrap();
    for depth in [126, 127, 128, 200] {
        let head = format!("{{\"extra\":{}0{},", "[".repeat(depth), "]".repeat(depth));
        let s = format!("{head}{}", &raw[1..]);
        fs::write(&path, &s).unwrap();
        let len = CrossPlatformKeptStore::open(&path).unwrap().len();
        start(&format!("deep{depth}"));
        println!(
            "  var ix: FixedArray[u64,99]=fixed_new()\n  var blob: FixedArray[u8,8192]=fixed_new()\n  var dst: FixedArray[u8,8192]=fixed_new()\n  let wire: Slice[u8]={}\n  if doc_open(exists: true,s: wire,edit index: ix.as_mut_slice(),edit blob: blob.as_mut_slice(),edit text: dst.as_mut_slice())!=0: return false\n  return doc_count(ix.as_slice())=={len}",
            b(s.as_bytes())
        );
    }
    let mut late = raw.as_bytes().to_vec();
    late.resize(25599, b' ');
    late.push(255);
    let mut surrogate = String::from(r#"{"entries":[{"display_name":"\ud800"}]}"#);
    surrogate.insert_str(0, &" ".repeat(79 - surrogate.find("\\ud800").unwrap() - 6));
    for (i, wire) in [late, surrogate.into_bytes()].into_iter().enumerate() {
        fs::write(&path, &wire).unwrap();
        let Err(DocumentsError::Io(msg)) = CrossPlatformKeptStore::open(&path) else {
            panic!("accepted bad input")
        };
        start(&format!("wire_error{i}"));
        println!(
            "  var ix: FixedArray[u64,99]=fixed_new()\n  var blob: FixedArray[u8,8192]=fixed_new()\n  var dst: FixedArray[u8,8192]=fixed_new()\n  let wire: Slice[u8]={}\n  if doc_open(exists: true,s: wire,edit index: ix.as_mut_slice(),edit blob: blob.as_mut_slice(),edit text: dst.as_mut_slice())!=1: return false\n  let n=doc_diagnostic(s: wire,edit dst: dst.as_mut_slice())\n  return base_compare(a: dst.as_slice().take(n),b: {})==0",
            b(&wire),
            b(msg.as_bytes())
        );
    }
    fs::remove_file(&path).unwrap();
}
