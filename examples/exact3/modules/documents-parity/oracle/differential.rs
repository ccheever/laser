mod audit_port;
use audit_port as k;
use exact_documents_parity as r;
use sha2::{Digest, Sha256};
use std::io::{Cursor, Read, Seek, Write};

fn manifest(i: usize, x: usize) -> Vec<u8> {
    let n = i as u64;
    let mut rows = vec![r::KeptDocumentEntry {
        doc_number: n,
        display_name: format!("é\n{i}"),
        read_write: x & 1 == 1,
        identity: match (x >> 6) % 4 {
            0 => r::KeptDocumentIdentity::AndroidSaf {
                persistable_uri: format!("content://x/tree/{i}"),
                is_tree: true,
            },
            1 => r::KeptDocumentIdentity::LinuxXdgPortal {
                portal_doc_id: format!("{i:x}"),
            },
            2 => r::KeptDocumentIdentity::WindowsNtfs {
                volume_serial: x as u32,
                file_index: n,
            },
            _ => r::KeptDocumentIdentity::Posix {
                device: n,
                inode: x as u64,
            },
        },
    }];
    let mode = (x >> 12) % 14;
    if mode == 0 || mode == 1 {
        rows.push(r::KeptDocumentEntry {
            doc_number: if mode == 1 { n } else { n / 2 },
            display_name: "".into(),
            read_write: false,
            identity: r::KeptDocumentIdentity::Posix {
                device: 0,
                inode: 0,
            },
        });
    }
    let mut entries = serde_json::to_string(&rows).unwrap();
    let mut h = Sha256::new();
    h.update(b"exact-kept-doc-v1\0");
    h.update(n.to_le_bytes());
    h.update(entries.as_bytes());
    let digest = format!("{:x}", h.finalize());
    let mut extra = String::new();
    match mode {
        2 => entries = entries.replace("\"identity\":{", "\"identity\":{\"extra\":1,"),
        3 => entries = entries.replace("\"identity\":{", "\"identity\":{\"WindowsNtfs\":1,"),
        4 => {
            entries = format!(
                "[[{n},\"é\\n{i}\",{},{}]]",
                rows[0].read_write,
                serde_json::to_string(&rows[0].identity).unwrap()
            )
        }
        5 => {
            extra = format!(
                "\"unknown\":{}false{},",
                "[".repeat(x % 200),
                "]".repeat(x % 200)
            )
        }
        6 => extra = "\"extra\":\"\\x\",".into(),
        7 => entries = entries.replace("é", "\\u00e9"),
        8 => entries = entries.replace("é", "\\uDBFF"),
        9 => extra = "\"extra\":\"\x01\",".into(),
        _ => {}
    }
    let version = if mode == 10 { 2 } else { 1 };
    let mut out=format!("{{\n{extra}\"version\":{version},\"next_number\":{n},\"entries\":{entries},\"sha256\":\"{digest}\"}}").into_bytes();
    if mode == 11 {
        out.push(i as u8);
    }
    out
}
fn drain(mut reader: impl Read, size: usize) -> Vec<u8> {
    let mut out = vec![];
    let mut tmp = [0; 97];
    loop {
        let n = reader.read(&mut tmp[..size]).unwrap();
        if n == 0 {
            return out;
        }
        out.extend_from_slice(&tmp[..n]);
    }
}
fn public_records(i: usize, x: usize) {
    let id = match x % 4 {
        0 => format!(r#"{{"Posix":{{"inode":{},"device":{i}}}}}"#, x as u64),
        1 => format!(
            r#"{{"WindowsNtfs":{{"volume_serial":{},"file_index":{i}}}}}"#,
            x as u32
        ),
        2 => format!(r#"{{"AndroidSaf":{{"persistable_uri":"a\u0000{i}","is_tree":true}}}}"#),
        _ => format!(r#"{{"LinuxXdgPortal":{{"portal_doc_id":"é{i}"}}}}"#),
    };
    let mut id = match (x >> 5) % 16 {
        0 => format!(r#"{{"Posix":[{i}]}}"#),
        1 => format!(r#"{{"WindowsNtfs":[4294967296,{i}]}}"#),
        2 => format!(r#"{{"AndroidSaf":["u{i}",false]}}"#),
        3 => r#"{"LinuxXdgPortal":[]}"#.into(),
        4 => format!(r#"{{"AndroidSaf":{{"is_tree":true,"is_tree":false,"unknown":{i}}}}}"#),
        5 => format!(r#"{{"Linux{i}":null}}"#),
        6 => r#"{"Posix":{"extra":1}}"#.into(),
        7 => r#"{"Posix":{"device":18446744073709551615,"inode":0}}"#.into(),
        8 => r#"{"WindowsNtfs":null}"#.into(),
        9 => format!(r#"{{"Posix":{{"device":1,"inode":{i}}},"Posix":null}}"#),
        _ => id,
    }
    .into_bytes();
    if i % 41 == 0 {
        id[2] = i as u8;
    }
    let mut entry = match (x >> 11) % 10 {
        0 => format!("[{i},\"abc\"]"),
        1 => format!(r#"{{"doc_number":{i},"doc_number":2}}"#),
        2 => format!(r#"{{"read_write":true,"doc_number":{i}}}"#),
        3 => format!("[{i},\"\",false,@]"),
        4 => format!(
            r#"{{"v":[[{}]],"doc_number":{i},"display_name":"x","identity":@,"read_write":true}}"#,
            x
        ),
        5 => format!("[{i},\"\",false,@,0]"),
        _ => format!(
            r#"{{"doc_number":{i},"display_name":"é\n{i}","read_write":false,"identity":@}}"#
        ),
    }
    .into_bytes();
    if let Some(at) = entry.iter().position(|&b| b == b'@') {
        entry.splice(at..=at, id.iter().copied());
    }
    let class = match (x >> 20) % 8 {
        0 => r#""none""#.to_owned(),
        1 => r#"{"complete":null}"#.into(),
        2 => r#""complete-unless-open""#.into(),
        3 => r#""complete-until-first-user-authentication""#.into(),
        4 => format!(r#""complete-{i}""#),
        5 => format!(r#"{{"none":{i}}}"#),
        6 => format!("[{i}]"),
        _ => format!(r#""\u{:04x}""#, x & 65535),
    };
    macro_rules! compare {
        ($ty:ident, $bytes:expr) => {{
            let bytes = &$bytes[..];
            let left = serde_json::from_slice::<r::$ty>(bytes)
                .map(|v| serde_json::to_vec(&v).unwrap())
                .map_err(|e| e.to_string());
            let right = serde_json::from_slice::<k::$ty>(bytes)
                .map(|v| serde_json::to_vec(&v).unwrap())
                .map_err(|e| e.to_string());
            assert_eq!(left, right, "{} {i} {bytes:?}", stringify!($ty));
        }};
    }
    compare!(KeptDocumentIdentity, id);
    compare!(KeptDocumentEntry, entry);
    compare!(FileProtectionClass, class.as_bytes());
}

fn main() {
    let mut x: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    let path = std::env::temp_dir().join(format!("manifest-{}", std::process::id()));
    let mut file = std::fs::File::create(&path).unwrap();
    let mut count = 0;
    for i in 0..1_000_000usize {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        public_records(i, x);
        let atom = [
            "",
            "\0",
            "\r\n",
            "é",
            "\"",
            "%2F",
            "tree/",
            "/document/",
            "\\",
            ":",
            "😀",
        ][x % 11];
        let uri = format!(
            "{}{atom}{i}",
            [
                "content://a.documents/tree/",
                "content://",
                "content://a.documents/document/",
                "file:/",
                "Content://",
                ""
            ][x % 6]
        );
        assert_eq!(
            format!("{:?}", r::validate_android_saf_uri(&uri)),
            format!("{:?}", k::validate_android_saf_uri(&uri)),
            "{i} {uri:?}"
        );
        let boundary = match (x >> 4) % 6 {
            0 => String::new(),
            1 => "b".repeat(70),
            2 => "b".repeat(71),
            _ => format!("{atom}{i}"),
        };
        macro_rules! stream {
            ($m:ident) => {{
                let mut parts = vec![];
                if x & 1 == 1 {
                    parts.push($m::MultipartPart::Text {
                        name: atom.into(),
                        value: uri.clone(),
                    });
                }
                if x & 2 == 2 {
                    parts.push($m::MultipartPart::Stream {
                        name: uri.clone(),
                        filename: atom.into(),
                        content_type: atom.into(),
                        reader: Box::new(Cursor::new(vec![i as u8; x % 20])),
                    });
                }
                $m::StreamingMultipartReader::new(&boundary, parts)
                    .map(|s| (s.content_type_header(), drain(s, 1 + x % 97)))
                    .map_err(|e| format!("{e:?}"))
            }};
        }
        assert_eq!(stream!(r), stream!(k), "{i} {x} {boundary:?} {uri:?}");
        let label = [
            "complete",
            "complete-unless-open",
            "complete-until-first-user-authentication",
            "none",
            "bad",
        ][x % 5];
        let flag = ["true", "false", "null", "0"][(x >> 7) % 4];
        let depth = if i % 23 == 0 { 1 + x % 205 } else { 1 };
        let value = format!("{}{i}{}", "[".repeat(depth), "]".repeat(depth));
        let policy = format!(
            r#"{{"ios_protection":"{label}","v":{value},"exclude_from_icloud_backup":{flag}}}"#
        );
        macro_rules! structured {
            ($m:ident) => {
                serde_json::from_str::<$m::FileStoragePolicy>(&policy)
                    .map(|p| serde_json::to_vec(&p).unwrap())
                    .map_err(|e| e.to_string())
            };
        }
        assert_eq!(structured!(r), structured!(k), "{i} {policy}");
        let tag = serde_json::from_str::<r::FileStoragePolicy>(&policy)
            .map(|p| p.ios_protection as u32 + 4 * (p.exclude_from_icloud_backup as u32))
            .unwrap_or(u32::MAX);
        assert_eq!(
            tag,
            k::k::doc_parse_policy(policy.as_bytes(), &mut vec![0; policy.len()]).unwrap(),
            "{i} {policy}"
        );
        let raw = manifest(i, x);
        file.rewind().unwrap();
        file.write_all(&raw).unwrap();
        file.set_len(raw.len() as u64).unwrap();
        macro_rules! result {
            ($v:expr) => {
                $v.map(|s| (s.len(), serde_json::to_vec(&s.get(i as u64)).unwrap()))
                    .map_err(|e| format!("{e:?}"))
            };
        }
        let expected = result!(r::CrossPlatformKeptStore::open(&path));
        let actual = result!(k::CrossPlatformKeptStore::from_bytes(
            path.clone(),
            true,
            &raw
        ));
        assert_eq!(
            expected,
            actual,
            "{i} {raw:?} {}",
            String::from_utf8_lossy(&raw)
        );
        count += 1;
    }
    std::fs::remove_file(path).unwrap();
    for label in [
        "manifest",
        "saf",
        "policy",
        "multipart",
        "identity",
        "entry",
        "protection",
    ] {
        println!("{label} {count}")
    }
}
