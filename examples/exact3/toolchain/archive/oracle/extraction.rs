use super::*;
use std::cell::RefCell;

include!("archive_fixture.rs");

thread_local! {
    static TRACE:RefCell<Option<Vec<serde_json::Value>>>=const{RefCell::new(None)};
}
pub fn record(name: &str, data: &[u8], pin: &str, reply: &[u64], job: &[u64], reason: &[u8]) {
    TRACE.with(|v| {
        if let Some(records) = &mut *v.borrow_mut() {
            records.push(json!([
                name,
                encoded(data),
                pin,
                reply,
                job,
                encoded(&reason[..job[3] as usize])
            ]));
        }
    })
}
fn compare(bytes: &[u8], expected: &str, target: &str, emit: bool) -> bool {
    let view = |r: Result<(Manifest, Files)>| r.map_err(|e| (e.code, e.reason, e.remedy));
    let answer = view(unpack(bytes, expected, target));
    TRACE.with(|slot| *slot.borrow_mut() = emit.then(Vec::new));
    let actual = view(xtc_unpack::run(bytes, expected, target));
    assert_eq!(actual, answer, "gzip size {}", bytes.len());
    if emit {
        let trace = TRACE.with(|slot| slot.borrow_mut().take().unwrap());
        let reply = match &answer {
            Ok((_, files)) => json!(files
                .iter()
                .map(|(k, (v, mode))| (k, encoded(v), mode))
                .collect::<Vec<_>>()),
            Err(e) => json!(e),
        };
        println!("{}", json!(["extract", trace, reply]));
    }
    answer.is_ok()
}
fn checked(bytes: &[u8]) -> bool {
    compare(bytes, &digest(bytes), exact_toolchain::TARGET, true)
}

fn construct(entries: &[(&[u8], &[u8], u32, u8)]) -> Vec<u8> {
    let mut tar = tar::Builder::new(Vec::new());
    for &(name, content, mode, kind) in entries {
        let mut h = tar::Header::new_ustar();
        h.as_mut_bytes()[..name.len()].copy_from_slice(name);
        h.set_size(content.len() as u64);
        h.set_mode(mode);
        h.set_entry_type(tar::EntryType::new(kind));
        h.set_cksum();
        tar.append(&h, content).unwrap();
    }
    gzip(&tar.into_inner().unwrap()).unwrap()
}
fn file(data: &[u8], executable: bool) -> exact_toolchain::File {
    exact_toolchain::File {
        bytes: data.len() as u64,
        sha256: digest(data),
        executable,
    }
}
pub fn fixed() {
    let host = exact_toolchain::TARGET;
    let name = component_entry(Component::Core, host);
    let mut m = manifest_files(&[]);
    m.target = host.into();
    m.files.insert(name.into(), file(b"ok", false));
    let input = archive(&m, &[(name, b"ok", b'0')]);
    assert!(checked(&input));
    compare(&input, "", host, true);
    compare(&input, &"a".repeat(64), host, true);
    compare(&input, &digest(&input), "wrong-host", true);
    for n in [0, 1, 7, input.len() - 1, input.len() / 2] {
        assert!(!checked(&input[..n]));
    }
    for n in [0, 511, 512, 1023, 1024, 1025, 1536] {
        checked(&gzip(&vec![0; n]).unwrap());
    }
    for i in [0, 511, 512, 1023] {
        let mut raw = vec![0; 1024];
        raw[i] = 1;
        checked(&gzip(&raw).unwrap());
    }
    let mut bad_header = vec![0; 1536];
    bad_header[0] = 1;
    checked(&gzip(&bad_header).unwrap());
    for (key, mode, kind) in [
        (&b"file"[..], 0o600, b'0'),
        (b"a", 0o777, b'0'),
        (b"a", 0o644, b'5'),
        (b"a", 0o600, b'2'),
        (b"../a", 0o644, b'0'),
        (b"a:b", 0o644, b'0'),
        (b"/b", 0o755, b'0'),
        (b"a//b", 0o644, b'0'),
        (b"a\\b", 0o644, b'0'),
        (b"\xff", 0o644, b'0'),
        (b"manifest.json", 0o644, b'0'),
        (b"other", 0o755, b'0'),
    ] {
        checked(&construct(&[(key, b"{}", mode, kind)]));
    }
    checked(&archive(&m, &[]));
    checked(&archive(&m, &[(name, b"ok", b'0'), (name, b"ok", b'0')]));
    checked(&archive(&m, &[("manifest.json", b"ok", b'0')]));
    checked(&archive(&m, &[(name, b"ok", b'0'), ("extra", b"ok", b'0')]));
    checked(&archive(&m, &[("other", b"ok", b'0')]));
    for i in 0..5 {
        let mut bad = m.clone();
        let f = bad.files.get_mut(name).unwrap();
        match i {
            0 => f.sha256 = digest(b"no"),
            1 => f.bytes = u64::MAX,
            2 => f.executable = true,
            3 => bad.version = 1,
            _ => bad.commit = "a".into(),
        }
        checked(&archive(&bad, &[(name, b"ok", b'0')]));
    }
    for extra in [".complete.json", "b", "z", "path/to/a", "λ"] {
        let mut two = m.clone();
        two.files.insert(extra.into(), file(b"bytes", false));
        let good = archive(&two, &[(name, b"ok", b'0'), (extra, b"bytes", b'0')]);
        assert_eq!(checked(&good), extra != ".complete.json");
        let bad = archive(&two, &[(name, b"ok", b'0'), (extra, b"wrong", b'0')]);
        assert!(!checked(&bad));
    }
    m.files.insert(name.into(), file(b"ok", true));
    let json = serde_json::to_vec(&m).unwrap();
    checked(&construct(&[
        (name.as_bytes(), b"ok", 0o755, b'0'),
        (b"manifest.json", &json, 0o755, b'0'),
    ]));
    let mut multi = gzip(&[]).unwrap();
    multi.extend(input);
    assert!(checked(&multi));
}

pub fn count_limit() {
    for count in [4095, 4096, 4097] {
        let names: Vec<_> = (0..count).map(|i| format!("f{i}")).collect();
        let entries = names
            .iter()
            .map(|k| (k.as_bytes(), &b""[..], 0o644, b'0'))
            .collect::<Vec<_>>();
        let bytes = construct(&entries);
        let hash = digest(&bytes);
        assert!(!compare(&bytes, &hash, exact_toolchain::TARGET, false));
        let e = unpack(&bytes, &hash, exact_toolchain::TARGET).unwrap_err();
        assert_eq!(
            e.reason,
            if count > 4096 {
                "duplicate or excess entry"
            } else {
                "missing manifest"
            }
        );
    }
    println!("3 exact entry-count comparisons");
}
