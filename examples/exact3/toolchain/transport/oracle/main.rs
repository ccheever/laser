use exact_toolchain::{http, release, Refusal, ReleaseHead, Result};
use serde_json::json;
use std::{ffi::OsStr, io::Read, os::unix::ffi::OsStrExt};
mod clock;
mod parents;
use exact_toolchain::{parts_for, Manifest, Use};
mod archives;
mod driver;
mod errors;
mod pem;
mod roots;
mod attempt;
mod settings;
mod bundle;
mod routes;
#[allow(unused_imports, dead_code)]
mod xtc;
struct Raw(Vec<u8>);
impl Raw {
    fn to_str(&self) -> std::result::Result<&str, ()> {
        std::str::from_utf8(&self.0).map_err(|_| ())
    }
}
struct Status(u16);
impl Status {
    fn as_u16(&self) -> u16 {
        self.0
    }
}
struct Wire<'a>(u16, Vec<Raw>, &'a [u8]);
impl<'a> Wire<'a> {
    fn status(&self) -> Status {
        Status(self.0)
    }
    fn headers(&self) -> &Self {
        self
    }
    fn get_all(&self, name: &str) -> &[Raw] {
        assert_eq!(name, "content-length");
        &self.1
    }
    fn body_mut(&mut self) -> &mut Self {
        self
    }
    fn as_reader(&mut self) -> &'a [u8] {
        self.2
    }
}
include!("reference.rs");
fn view<T>(r: Result<T>) -> std::result::Result<T, (&'static str, String, Option<String>)> {
    r.map_err(|e| (e.code, e.reason, e.remedy))
}
fn response(status: u16, headers: &[Vec<u8>], body: &[u8], limit: u64, emit: bool) -> bool {
    let original = Wire(status, headers.iter().cloned().map(Raw).collect(), body);
    let a = view(stock_response(original, limit));
    let b = view(driver::response(
        status,
        headers.iter().map(Vec::as_slice),
        body,
        "data",
        limit,
        "missing",
        "bounds",
        |_| None,
    ));
    assert_eq!(a, b, "{status} {headers:?} {body:?} {limit}");
    if emit {
        let tag = match &a {
            Ok(Some(v)) => {
                assert_eq!(v, body);
                0
            }
            Ok(None) => 1,
            Err((code, text, remedy)) => {
                assert!(remedy.is_none());
                match *code {
                    "toolchain.origin-redirect" => 2,
                    "missing" => 3,
                    "bounds" => 6,
                    "toolchain.origin-truncated" if text.contains("decimal") => 4,
                    "toolchain.origin-truncated" if text.contains("single") => 5,
                    "toolchain.origin-truncated" => 7,
                    _ => unreachable!(),
                }
            }
        };
        let reason = a.as_ref().err().map(|v| v.1.as_str()).unwrap_or("");
        println!(
            "{}",
            json!(["response", status, headers, body.len(), limit, tag, reason])
        );
    }
    a.is_ok()
}
fn fixed() {
    assert!(generated::compare_decode::<32>(&"12".repeat(32)));
    assert!(!generated::compare_decode::<32>("bad"));
    assert_eq!(driver::policy(true, true), 7);
    let now = std::time::Duration::new(1, 3);
    assert_eq!(driver::clock_left(Some(now), now), Some(std::time::Duration::ZERO));
    parents::cases();
    pem::cases();
    roots::cases();
    attempt::cases();
    settings::cases();
    bundle::cases();
    errors::cases();
    routes::cases();
    archives::cases();
    stage_cases();
    clock::cases();
    records();
    heads();
    read_cases();
    for key in ["", "猫", &"A".repeat(64), &"a".repeat(63), &"f".repeat(65)] {
        for k in [1, 4, 6] {
            let expected = if k == 1 {
                release::commit_path(key).map(|_| ())
            } else {
                name_guard(k, key)
            };
            let refusal = view(expected).unwrap_err();
            assert_eq!(view(driver::name(k, key)).unwrap_err(), refusal);
            println!("{}", json!(["bad_name", k, key, refusal]));
        }
    }
    for label in ["head", "archive", "signing key", "file 猫"] {
        for (actual, observed) in [(3, 8), (8, 9), (8, 7)] {
            let expected = changed(label, &[0; 8][..actual], 8, observed).unwrap_err();
            let mut dst = [0; 128];
            let n = xtc::xtc_release_read_reason(4, 8, label.as_bytes(), &[], &mut dst).unwrap();
            assert_eq!(&dst[..n as usize], expected.reason.as_bytes());
            println!("{}", json!(["changed", label, actual, observed, expected.reason]));
        }
    }
    for s in [
        "",
        "1",
        "0.1.2",
        "01.2.3",
        "1.2.3-",
        "1.2.3+",
        "1.2.3-a+build.07",
        "1.0.0-01",
        "0.0.0--",
        "0.0.0++",
        "1.2.3.4",
        "1.2.3-x..y",
        "1.2.3+f-g",
        "1.2.3_",
        "1.2.3-ß",
        "1.2.3\n",
        &format!("1.2.3-{}", "x".repeat(58)),
        &format!("1.2.3-{}", "x".repeat(59)),
    ] {
        let a = release::is_valid_semver_label(s);
        assert_eq!(
            a,
            xtc::xtc_release_is_valid_semver_label(s.as_bytes()).unwrap()
        );
        println!("{}", json!(["label", s, a]));
    }
    for s in [
        None,
        Some(""),
        Some("+2"),
        Some("00001"),
        Some("60000"),
        Some("060001"),
        Some("0"),
        Some("10 "),
        Some("+"),
        Some("-1"),
        Some("18446744073709551616"),
    ] {
        let a = view(stock_timeout(s.map(Into::into)));
        assert_eq!(a, view(driver::timeout(s.map(OsStr::new))));
        println!("{}", json!(["timeout", s, a.unwrap_or_default()]));
    }
    for key in [
        "",
        "abc",
        &"0".repeat(40),
        &"a".repeat(40),
        &"X".repeat(40),
        &"f".repeat(64),
        &"F".repeat(64),
        "猫",
    ] {
        for kind in [1, 2] {
            let a = if kind == 1 {
                release::commit_path(key)
            } else {
                Ok(release::blob_path(key))
            };
            let a = view(a.map(|p| p.to_str().unwrap().to_owned()));
            assert_eq!(a, view(driver::name(kind, key)));
            println!("{}", json!(["name", kind, key, a.ok()]));
        }
    }
    let commit = "a".repeat(40);
    let hash = "b".repeat(64);
    for (k, value, want) in [
        (0, "".to_owned(), "head.json".to_owned()),
        (
            5,
            format!("{commit}.json"),
            format!("commits/{commit}.json"),
        ),
        (3, "timestamp.txt".into(), "trust/timestamp.txt".into()),
        (4, hash.clone(), format!("catalog/{hash}.txt")),
        (6, hash.clone(), format!("{hash}.tar.gz")),
    ] {
        let result = driver::name(k, &value).unwrap();
        assert_eq!(result, want);
        let path = format!("/distribution/{want}");
        assert_eq!(path, driver::url("/distribution///", &result));
        println!("{}", json!(["request", k, value, want, path]));
    }
    for bytes in [
        vec![],
        vec![0, 255, 17, 31, 128],
        (0..32).collect(),
        (64..128).collect(),
    ] {
        let text = release::signature_hex(&bytes);
        let mut out = vec![0; text.len()];
        assert!(xtc::xtc_release_signature_hex(&bytes, &mut out).unwrap());
        assert_eq!(out, text.as_bytes());
        println!("{}", json!(["signature", bytes, text]));
    }
    for (a, b, s) in [(0, 0, ""), (u64::MAX, 123, "linux"), (1, u64::MAX, "\nλ")] {
        let head = ReleaseHead {
            sequence: a,
            signed_at: b,
            target: s.into(),
            commit: commit.clone(),
            record_sha256: "c".repeat(64),
            core_sha256: hash.clone(),
            signature: "ignored".into(),
        };
        let result = release::signed_message(&head);
        assert_eq!(driver::message(&head), result);
        println!(
            "{}",
            json!([
                "message",
                a,
                b,
                s,
                head.commit,
                head.record_sha256,
                head.core_sha256,
                result
            ])
        );
    }
    for base in [
        "",
        "https://example.com",
        "https://example.com/",
        "https://bad..name",
        "http://127.0.0.1:80/a",
        "http://[::1]:1/dist",
        "http://localhost:2",
        "https://x/%gg",
        "https://a/?b",
        "https://user@a",
        "https://a/b#c",
        "https://λ.test",
    ] {
        for allow in [false, true] {
            let a = view(http::validate_origin_url(base, allow));
            assert_eq!(a, view(driver::origin(base, allow)));
            println!("{}", json!(["origin", base, allow, a.is_ok()]));
        }
    }
    for status in [
        0, 199, 200, 201, 299, 300, 301, 399, 400, 403, 404, 405, 500, 599,
    ] {
        response(status, &[], b"abc", 3, true);
    }
    for values in [
        "",
        " ",
        "0",
        "1",
        "3",
        "3,3",
        "\t003 ",
        "+3",
        "3\n",
        "-1",
        "18446744073709551615",
        "18446744073709551616",
        "3 3",
        "4",
        "3|3",
        "3|03",
        "3|4",
        "3|2",
        "\t|0",
    ] {
        let hs: Vec<_> = values.split('|').map(|x| x.as_bytes().to_vec()).collect();
        for (n, limit) in [(3, 3), (4, 3), (0, u64::MAX)] {
            response(200, &hs, &b"abcd"[..n], limit, true);
        }
    }
    response(200, &[vec![255]], &[], 0, true);
    response(200, &[], &vec![1; 8193], 8192, true);
    response(200, &[b"8193".to_vec()], &vec![1; 8193], 8193, true);
}

mod generated;
fn bench(arm: &str) {
    use std::{hint::black_box, time::Instant};
    let labels = [
        "1.2.3", "0.0.0-dev+linux.1", "01.2.3", "1.0.0-",
        "1.2.3+meta", "v1.0.0", "1.2.3-abc.0", "1.2.3+🚀",
    ];
    let mut accepted = 0u64;
    let start = Instant::now();
    for s in labels.iter().cycle().take(1_000_000) {
        let label = black_box(*s);
        let ok = if arm == "k" {
            xtc::xtc_release_is_valid_semver_label(label.as_bytes()).unwrap()
        } else {
            release::is_valid_semver_label(label)
        };
        accepted += u64::from(black_box(ok));
    }
    println!("{} {accepted}", start.elapsed().as_nanos());
}

fn main() {
    if let Some(arm @ ("rust" | "k" | "control")) = std::env::args().nth(1).as_deref() {
        return bench(arm);
    }
    if std::env::args().nth(1).as_deref() == Some("generated") {
        generated::run()
    } else {
        fixed()
    }
}

fn read_cases() {
    use std::{fs, path::Path};
    let hash = "1".repeat(64);
    let dir = Path::new("wire-read");
    fs::create_dir_all(dir).unwrap();
    let file = dir.join(release::blob_path(&hash));
    let absolute = std::path::absolute(&file).unwrap();
    let root = fs::File::open(dir).unwrap();
    for size in [0, 1, 8, 65536, 65537, 131073] {
        let raw = (0..size).map(|i| i as u8).collect::<Vec<_>>();
        fs::write(&file, &raw).unwrap();
        for (kind, exact, limit, path) in [
            ("head", false, 7, &absolute),
            ("record", false, 0, &file),
            ("signing key", false, size, &absolute),
            ("archive", true, size + 1, &file),
            ("archive", true, size, &file),
            ("archive", true, 5, &file),
            ("λ", false, u64::MAX, &file),
        ] {
            let stock = if exact {
                release::read_blob(&root, &hash, Some(limit))
            } else {
                release::read(path, limit, kind, "unavailable")
            };
            let got =
                driver::read_object(path, limit, exact, kind, "unavailable", |abs, invalid| {
                    assert_eq!(abs, path.is_absolute());
                    assert_eq!(
                        invalid,
                        if kind == "head" {
                            "toolchain.head-invalid"
                        } else {
                            "unavailable"
                        }
                    );
                    let f = fs::File::open(path).unwrap();
                    let m = f.metadata().unwrap();
                    Ok((f, m))
                });
            let a = view(stock);
            assert_eq!(a, view(got), "kind={kind} size={size} limit={limit}");
            let (tag, reason) = match a {
                Ok(v) => {
                    assert_eq!(v, raw);
                    (0, String::new())
                }
                Err(("toolchain.archive-size", s, None)) => (2, s),
                Err((_, s, None)) => (3, s),
                _ => unreachable!(),
            };
            println!(
                "{}",
                json!([
                    "read",
                    kind,
                    path.is_absolute(),
                    size,
                    limit,
                    exact,
                    tag,
                    reason
                ])
            );
        }
    }
    fs::remove_file(file).unwrap();
    fs::remove_dir(dir).unwrap();
}

fn signed(target: &str, sequence: u64, signed_at: u64) -> (ReleaseHead, [u8; 32]) {
    use ring::signature::{Ed25519KeyPair, KeyPair};
    let fixture = Ed25519KeyPair::from_seed_unchecked(&[42; 32]).unwrap();
    let mut head = ReleaseHead {
        sequence,
        signed_at,
        target: target.to_owned(),
        commit: "ae".repeat(20),
        record_sha256: "3f".repeat(32),
        core_sha256: "90".repeat(32),
        signature: String::new(),
    };
    head.signature = release::signature_hex(
        fixture
            .sign(release::signed_message(&head).as_bytes())
            .as_ref(),
    );
    (head, fixture.public_key().as_ref().try_into().unwrap())
}
fn compare_head(s: &[u8], key: &[u8; 32], emit: bool) -> bool {
    let a = view(release::verify_head(s, key));
    let b = view(driver::verify_head(s, key));
    assert_eq!(a, b, "head {:?}, key {key:?}", String::from_utf8_lossy(s));
    if emit {
        let tag = match &a {
            Ok(_) => 0,
            Err(("toolchain.head-invalid", _, None)) => 1,
            Err(("toolchain.head-signature", _, None)) => 2,
            Err(("toolchain.head-target", _, None)) => 3,
            _ => unreachable!(),
        };
        println!("{}", json!(["head", s, key, tag, a.as_ref().ok()]));
    }
    a.is_ok()
}
fn heads() {
    for target in [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-pc-windows-msvc",
        "any",
        "other-CPU",
        "bad/target",
        "",
        "π",
        "-",
        "aarch64-apple-ios",
    ] {
        let (h, key) = signed(target, 1, 0);
        compare_head(&serde_json::to_vec(&h).unwrap(), &key, true);
    }
    let (h, key) = signed("aarch64-apple-darwin", u64::MAX, 1 << 63);
    let raw = serde_json::to_string(&h).unwrap();
    let seq = json!([
        h.sequence,
        h.signed_at,
        h.target,
        h.commit,
        h.record_sha256,
        h.core_sha256,
        h.signature
    ])
    .to_string();
    let sorted = json!(h).to_string();
    let mut invalid = raw.as_bytes().to_vec();
    invalid[14] = 0xff;
    compare_head(&invalid, &key, true);
    compare_head(raw.as_bytes(), &[0; 32], true);
    for s in [
        raw.clone(),
        sorted,
        seq.clone(),
        format!("\r\n{raw}\t "),
        raw.replace("target", r"\u0074arget")
            .replace("apple", r"\u0061pple"),
        raw.replace("target", "unknown"),
        raw.replace("target", "commit"),
        raw.replacen('{', r#"{"sequence":1,"#, 1),
        raw.replacen('{', r#"{"no":1,"#, 1),
        raw.replace(&h.sequence.to_string(), "0"),
        raw.replace(&h.sequence.to_string(), "-0"),
        raw.replace(&h.sequence.to_string(), "18446744073709551616"),
        raw.replace(&h.signed_at.to_string(), "1.0"),
        raw.replace(&h.signed_at.to_string(), "1"),
        raw.replace(&h.signature, "00"),
        raw.replace(&h.signature, &h.signature.to_ascii_uppercase()),
        raw.replace(&h.signature, &"0".repeat(128)),
        raw.replace(&h.signature, &"f".repeat(128)),
        raw.replace(&h.commit, &"A".repeat(40)),
        raw.replace(&h.commit, &"a".repeat(39)),
        raw.replace(&h.core_sha256, &"3".repeat(63)),
        raw.replace(&h.record_sha256, &"g".repeat(64)),
        raw.replace(&h.target, "unknown"),
        raw.replace(&h.target, r"\ud800"),
        raw.replace(&h.target, r"\ud83d\udc31"),
        raw.replace(&h.target, "aarch64-apple-ios"),
        format!("{raw}[]"),
        raw[..raw.len() - 1].into(),
        seq.replace(']', ",0]"),
        "[]".into(),
        "null".into(),
        String::new(),
    ] {
        compare_head(s.as_bytes(), &key, true);
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Record {
    pub commit: String,
    pub tree: Option<String>,
    pub version: Option<String>,
    pub target: String,
    pub core: (String, u64),
    pub parts: std::collections::BTreeMap<String, (String, u64)>,
}

fn compare_record(raw: &[u8], commit: &str, target: Option<&str>, emit: bool) -> bool {
    let a = view(
        release::CommitRecord::parse(raw, commit, target).map(|r| Record {
            commit: r.commit.clone(),
            tree: r.tree().map(String::from),
            version: r.version().map(String::from),
            target: r.target().to_owned(),
            core: (r.core_hash().to_owned(), r.core_bytes()),
            parts: r.parts_map(),
        }),
    );
    let b = view(driver::parse_record(raw, commit, target).map(|row| {
        let (_, hash, size) = row.pin(0);
        let pins = (1..=row.part_count()).map(|i| row.pin(i)).collect::<Vec<_>>();
        assert!(pins.windows(2).all(|pair| pair[0].0 < pair[1].0));
        Record {
            commit: row.field(0).to_owned(),
            tree: row.tree().map(String::from),
            version: row.version().map(String::from),
            target: row.field(6).to_owned(),
            core: (hash.to_owned(), size),
            parts: pins.into_iter().map(|(n,h,b)| (n.to_owned(), (h.to_owned(), b))).collect(),
        }
    }));
    assert_eq!(
        a,
        b,
        "record {:?} {commit:?} {target:?}",
        String::from_utf8_lossy(raw)
    );
    if emit {
        let answer = a
            .as_ref()
            .ok()
            .map(|r| json!([r.commit, r.tree, r.version, r.target, r.core, r.parts]));
        println!("{}", json!(["record", raw, commit, target, answer]));
    }
    a.is_ok()
}
fn records() {
    let name = "aarch64-apple-darwin";
    let hash = "9a".repeat(32);
    let part = json!({"hash":"df".repeat(32),"archive_bytes":1});
    let v = json!({"commit":"C","hash":hash,"archive_bytes":536870912u64,"target":name,"parts":{"web-motion":part}});
    let raw = v.to_string();
    let mut ordered = v.clone();
    ordered["parts"]["android-host"] = json!({"hash":hash,"archive_bytes":2});
    ordered["parts"]["javascript"] = json!({"hash":"ad".repeat(32),"archive_bytes":3});
    compare_record(ordered.to_string().as_bytes(), "C", None, true);
    for t in [None, Some(name), Some(""), Some("x86_64-pc-windows-msvc")] {
        compare_record(raw.as_bytes(), "C", t, true);
    }
    compare_record(raw.as_bytes(), "c", None, true);
    compare_record(raw.replace("\"C\"", "\"\"").as_bytes(), "", None, true);
    for k in [
        "commit",
        "target",
        "tree",
        "version",
        "hash",
        "archive_bytes",
        "parts",
    ] {
        let mut copy = v.clone();
        copy.as_object_mut().unwrap().remove(k);
        compare_record(&serde_json::to_vec(&copy).unwrap(), "C", None, true);
        copy[k] = serde_json::Value::Null;
        compare_record(&serde_json::to_vec(&copy).unwrap(), "C", None, true);
    }
    for part_name in [
        "javascript",
        "browser",
        "web-motion",
        "web-bake",
        "ios-host",
        "ios-dev-host",
        "ios-sim-host",
        "android-host",
        "game-engine",
        "managed-rust",
        "debug-symbols",
        "core",
        "Browser",
        "unknown",
        "",
    ] {
        compare_record(
            raw.replace("web-motion", part_name).as_bytes(),
            "C",
            None,
            true,
        );
    }
    for (k, x) in [
        ("archive_bytes", json!(0)),
        ("archive_bytes", json!(536870913)),
        ("archive_bytes", json!(-1)),
        ("archive_bytes", json!(1.0)),
        ("archive_bytes", json!(1)),
        ("hash", json!("F".repeat(64))),
        ("hash", json!("f".repeat(63))),
        ("target", json!("any")),
        ("target", json!("aarch64-apple-ios")),
        ("target", json!("x86_64-pc-windows-msvc")),
        ("version", json!("1.2.3-rc.1")),
        ("version", json!("1.02.3")),
        ("version", json!("")),
        ("tree", json!("α\0/\n")),
        ("tree", json!("")),
        ("tree", json!([])),
        ("parts", json!({})),
        ("parts", json!([])),
        (
            "parts",
            json!({"browser":part,"javascript":part,"web-motion":part}),
        ),
        ("parts", json!({"browser":[hash,10]})),
        ("parts", json!({"browser":[hash,10,2]})),
        ("parts", json!({"browser":{"hash":"xyz","archive_bytes":1}})),
        ("parts", json!({"browser":{"hash":hash,"archive_bytes":0}})),
        (
            "parts",
            json!({"browser":{"hash":hash,"archive_bytes":536870913u64}}),
        ),
        (
            "parts",
            json!({"browser":{"hash":hash,"archive_bytes":1,"other":{}}}),
        ),
        ("parts", json!({"browser":{}})),
        ("other", json!([null, true, false, 0.5, {}])),
    ] {
        let mut copy = v.clone();
        copy[k] = x;
        compare_record(&serde_json::to_vec(&copy).unwrap(), "C", None, true);
    }
    for s in [
        raw.replacen('{', r#"{"hash":"x","#, 1),
        raw.replacen('{', r#"{"version":null,"version":"1.2.3","#, 1),
        raw.replace("web-motion", r"web\u002dmotion"),
        raw.replace("archive_bytes", r"archive_\u0062ytes"),
        raw.replace(r#""web-motion":{"#, r#""web-motion":{"archive_bytes":1,"#),
        raw.replace(r#""web-motion":{"#, r#""web-motion":{"other":"\ud800","#),
        raw.replacen('{', r#"{"other":"\ud800","#, 1),
        raw.replace(r#""web-motion":{"#, r#""web-motion":["",0],"web-motion":{"#),
        raw.replace(r#""web-motion":{"#, r#""web-motion":{},"web-motion":{"#),
        raw.replace(
            r#""web-motion":{"#,
            r#""web-motion":["",0],"web-motion":["",1],"web-motion":{"#,
        ),
        raw.replace("536870912", "18446744073709551616"),
        format!("{raw}[]"),
        json!(["C", null, null, name, hash, 1, {}]).to_string(),
        raw[..raw.len() - 1].into(),
        "".into(),
    ] {
        compare_record(s.as_bytes(), "C", None, true);
    }
    // Top-level unknown values are buffered by serde(flatten). Unlike
    // IgnoredAny, a malformed child must stop the enclosing traversal.
    for (extra, accepted) in [
        (r#"[true]"#, true),
        (r#"[tru]"#, false),
        (r#"{"a":true}"#, true),
        (r#"{"a":tru}"#, false),
        (r#"[1]"#, true),
        (r#"[1,]"#, false),
    ] {
        let value = raw.replacen('{', &format!(r#"{{"x":{extra},"#), 1);
        if !accepted {
            let err = release::CommitRecord::parse(value.as_bytes(), "C", None).err().unwrap();
            assert_eq!(err.code, "toolchain.record-invalid");
        }
        assert_eq!(compare_record(value.as_bytes(), "C", None, true), accepted);
    }
}

// Inject only the result of the syscall. Compile the original release
// function unchanged and exercise both errno values on every host.
mod sync_fixture {
    use super::{refuse, Result};
    pub struct File(pub i32);
    impl File {
        pub fn sync_all(&self) -> std::io::Result<()> {
            Err(std::io::Error::from_raw_os_error(self.0))
        }
    }
    include!("sync_reference.rs");
}

fn stage_cases() {
    use std::{fs, os::unix::fs::PermissionsExt};
    let work = tempfile::tempdir().unwrap();
    let directory = work.path();
    let mut held = vec![];
    for (len, mode) in [
        (0, 0o600),
        (1, 0o400),
        (25, 0o755),
        (65536, 0o644),
        (65537, 0o600),
    ] {
        let bytes = (0..len).map(|i| i as u8).collect::<Vec<_>>();
        let permissions = fs::Permissions::from_mode(mode);
        let a = release::staged_file(directory, &bytes, permissions.clone()).unwrap();
        let b = driver::staged_file(directory, &bytes, permissions).unwrap();
        for f in [a, b] {
            assert_eq!(f.path().parent(), Some(directory));
            assert_eq!(fs::read(f.path()).unwrap(), bytes);
            assert_eq!(
                fs::metadata(f.path()).unwrap().permissions().mode() & 0o777,
                mode
            );
            assert!(!held.contains(&f.path().to_owned()));
            held.push(f.path().to_owned());
        }
        assert!(held.iter().all(|p| !p.exists()));
        println!("{}", json!(["stage", len, false, 0, "", ""]));
    }
    for path in [directory.join("absent"), directory.join("absent/child")] {
        let mode = fs::Permissions::from_mode(0o644);
        let a = view(release::staged_file(&path, b"x", mode.clone()).map(drop));
        let b = view(driver::staged_file(&path, b"x", mode).map(drop));
        // Each operation independently requests a unique random basename.
        // Validate that suffix before comparing the entire stable prefix.
        let normalize = |(code, text, remedy): (&'static str, String, Option<String>)| {
            let (base, token) = text.rsplit_once("/.tmp").unwrap();
            assert_eq!(token.len(), 7);
            assert!(
                token.ends_with('"') && token.as_bytes()[..6].iter().all(u8::is_ascii_alphanumeric)
            );
            assert!(base.ends_with(&format!("at path {}{}", char::from(34), path.display())));
            (code, base.to_owned(), remedy)
        };
        assert_eq!(normalize(a.unwrap_err()), normalize(b.unwrap_err()));
        println!("{}", json!(["stage", 1, false, 1, "", ""]));
    }
    let object = "app.json";
    let dir = fs::File::open(directory).unwrap();
    let (socket, _other) = std::os::unix::net::UnixStream::pair().unwrap();
    let invalid = fs::File::from(std::os::fd::OwnedFd::from(socket));
    let success = view(release::sync_after_replace(&dir, object));
    assert_eq!(success, view(driver::sync_after_replace(&dir, object)));
    assert_eq!(success, Ok(()));
    println!("{}", json!(["stage", 0, true, 0, "", ""]));

    let live = view(release::sync_after_replace(&invalid, object));
    assert_eq!(live, view(driver::sync_after_replace(&invalid, object)));
    let observed = invalid.sync_all().unwrap_err().raw_os_error().unwrap();
    assert!([9, 22].contains(&observed), "unexpected socket errno {observed}");
    for errno in [9, 22] {
        let file = sync_fixture::File(errno);
        let stock = view(sync_fixture::sync_after_replace(&file, object));
        assert_eq!(stock, view(driver::sync_effect(object, || file.sync_all())));
        if observed == errno {
            assert_eq!(live, stock);
        }
        let (code, reason, remedy) = stock.unwrap_err();
        assert_eq!((code, remedy), ("toolchain.durability-uncertain", None));
        let error = file.sync_all().unwrap_err().to_string();
        println!("{}", json!(["stage", 0, true, 6, error, reason]));
    }
}
