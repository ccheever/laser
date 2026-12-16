// Run against the very same bridge and bindings as the Cargo adapter.
mod bridge;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
use bridge::*;

const LIMIT: usize = 268_435_454;

fn padded(suffix: &[u8]) -> Vec<u8> {
    let mut v = vec![b' '; LIMIT];
    v[LIMIT - suffix.len()..].copy_from_slice(suffix);
    v
}

#[test]
fn large_manifest() {
    let s = padded(br#"{"worlds":{"arena":"pkg"}}"#);
    let v: serde_json::Value = serde_json::from_slice(&s).unwrap();
    let want = frame(["arena", v["worlds"]["arena"].as_str().unwrap()]);
    assert_eq!(
        tape(s.len(), |e, t, d| at_world_manifest(&s, e, t, d)).unwrap(),
        want
    );
}

#[test]
fn large_artifact() {
    let s = padded(br#"{"reason":"compiler-artifact","target":{"name":"exact_apple_world_table"},"filenames":["first.a"]}"#);
    let v: serde_json::Value = serde_json::from_slice(&s).unwrap();
    let want = v["filenames"][0].as_str().unwrap().as_bytes();
    assert_eq!(
        tape(s.len(), |e, t, d| at_world_artifact(&s, e, t, d)).unwrap(),
        want
    );
}

#[test]
fn large_cargo_manifest() {
    let s = padded(b"[package.metadata.exact.world]\nassets=true\n");
    let v: toml::Value = toml::from_str(str::from_utf8(&s).unwrap()).unwrap();
    let want = v["package"]["metadata"]["exact"]["world"]["assets"]
        .as_bool()
        .unwrap();
    assert_eq!(
        tape(s.len(), |e, t, d| at_world_renderer(
            &s,
            b"p",
            b"Cargo.toml",
            false,
            true,
            false,
            e,
            t,
            d
        ))
        .unwrap(),
        [want as u8]
    );
}

#[test]
fn dense_documents_retry() {
    let items = "0,".repeat(3000);
    let json = format!(r#"{{"extra":[{items}1],"worlds":{{"arena":"pkg"}}}}"#);
    let cargo = format!("extra=[{items}1]\n[package.metadata.exact.world]\nassets=false");
    let mut attempts = 0;
    let got = tape(json.len(), |e, t, d| {
        attempts += 1;
        at_world_manifest(json.as_bytes(), e, t, d)
    })
    .unwrap();
    assert_eq!(got, frame(["arena", "pkg"]));
    assert!(attempts > 1);
    attempts = 0;
    let got = tape(cargo.len(), |e, t, d| {
        attempts += 1;
        at_world_renderer(
            cargo.as_bytes(),
            b"p",
            b"Cargo.toml",
            false,
            true,
            false,
            e,
            t,
            d,
        )
    })
    .unwrap();
    assert_eq!(got, [0]);
    assert!(attempts > 1);
}

// A large completion can need both event and output retries. Keep the same
// completion identity until K publishes the archive request exactly once.
#[test]
fn target_retries_before_publication() {
    let items = "0,".repeat(3000);
    let pkg = "p".repeat(320);
    let json = format!(r#"{{"extra":[{items}1],"worlds":{{"arena":"{pkg}"}}}}"#);
    for (debug, snapshot, flags) in [
        (false, false, 0),
        (true, false, 1),
        (false, true, 2),
        (true, true, 3),
    ] {
        let mut job = [0u64; 17];
        job[0] = 8;
        let mut c = [0u64; 8];
        for (s, op) in [("", 4), ("", 8), (&json[..], 19)] {
            c[7] = s.len() as u64;
            let old = job;
            let result = tape(s.len(), |e, t, d| {
                assert_eq!(job, old);
                at_build_target_world_archive(&mut job, &c, s.as_bytes(), debug, snapshot, e, t, d)
            })
            .unwrap();
            assert_eq!((job[11], job[16], job[1]), (op, flags, old[1] + 1));
            if op == 19 {
                assert_eq!(result, frame(["arena", pkg.as_str()]));
            }
            c[..4].copy_from_slice(&job[9..13]);
            c[4] = 1;
        }
    }
}
