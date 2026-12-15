use exact_toolchain::{http, release, Refusal, ReleaseHead, Result};
use serde_json::json;
use std::{ffi::OsStr, io::Read, os::unix::ffi::OsStrExt};
mod driver;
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
        headers,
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
    read_cases();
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
fn main() {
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
