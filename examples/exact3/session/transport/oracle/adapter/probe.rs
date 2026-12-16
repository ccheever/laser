pub use exact_session::api;
mod client;
mod directories;
mod ses_bindings;
pub use directories::socket;
mod lines;
use exact_engine_api::{CapabilityInfo, Engine, Kind};

fn main() {
    if std::env::args()
        .nth(1)
        .is_none_or(|fault| fault.contains("host_"))
    {
        frame_probes();
    }
    // session/origin calls this public, single-loan K entry directly.
    assert!(ses_bindings::ses_under_root(b"/a", b"/a/b").unwrap());
    assert!(!ses_bindings::ses_under_root(b"/a", b"/ab").unwrap());
    let dir = tempfile::tempdir().unwrap();
    let app = dir.path();
    // Assert the externally observed values even when a host call would
    // accidentally clean up the remaining descriptor at the end of scope.
    assert_eq!(
        directories::id(app).unwrap(),
        exact_session::id(app).unwrap()
    );
    assert_eq!(
        directories::default_dir(app).unwrap(),
        exact_session::default_dir(app).unwrap()
    );
    let root = app.join(".exact");
    let child = root.join("s");
    assert_eq!(socket(&child), exact_session::socket(&child));
    assert!(directories::under_session_root(app, &child));
    assert!(!directories::under_session_root(app, &app.join("other")));
    assert_eq!(
        directories::canonical_destination(&child).unwrap(),
        app.canonicalize().unwrap().join(".exact/s")
    );
    for raw in [
        "",
        "relative/path",
        "//two",
        ".//./parent/../tail/",
        "///many",
    ] {
        let p = std::path::Path::new(raw);
        let expected = std::path::absolute(p)
            .map(|p| p.into_os_string())
            .map_err(|e| (e.kind(), e.to_string()));
        let actual = directories::absolute(p)
            .map(|p| p.into_os_string())
            .map_err(|e| (e.kind(), e.to_string()));
        assert_eq!(actual, expected, "{raw:?}");
    }
    std::fs::create_dir(&root).unwrap();
    let alias = app.join("alias");
    std::os::unix::fs::symlink(app, &alias).unwrap();
    assert!(directories::under_session_root(&alias, &child));
    assert!(!directories::under_session_root(&alias, &app.join("other")));
    directories::ignore_session_root(&root).unwrap();
    assert_eq!(std::fs::read(root.join(".gitignore")).unwrap(), b"*\n");
    let long = std::path::PathBuf::from("a".repeat(131073));
    assert!(directories::under_session_root(
        &long,
        &long.join(".exact/x")
    ));
    assert_eq!(socket(&long), exact_session::socket(&long));
    let c = CapabilityInfo {
        session: 2,
        ticket: 1,
        generation: 3,
        owner: 7,
        kind: Kind::Subscription,
    };
    assert_eq!(client::Client::info(&c), c);
    lines::main();
}

// Compare all observable effects including the bytes left for a subsequent
// reply and the prefix already copied when a fill fails.
fn frame_probes() {
    use std::io::{self, BufReader, Read};
    struct Stream<'a> {
        remaining: &'a [u8],
        step: usize,
        fail: bool,
    }
    impl Read for Stream<'_> {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            self.step += 1;
            match self.step {
                1 | 3 => Err(io::ErrorKind::Interrupted.into()),
                4 if self.fail => Err(io::ErrorKind::PermissionDenied.into()),
                _ => self.remaining.read(buf),
            }
        }
    }
    let outcome = |e: io::Error| (e.kind(), e.to_string());
    for bytes in [&b""[..], b"\nsecond", b"unfinished", b"abc\ndef", b"\xff\n"] {
        for fail in [false, true] {
            let stream = || {
                BufReader::with_capacity(
                    2,
                    Stream {
                        remaining: bytes,
                        step: 0,
                        fail,
                    },
                )
            };
            let (mut original, mut linked) = (stream(), stream());
            let (mut a, mut b) = (Vec::new(), Vec::new());
            let rust = exact_session_host::read_reply(&mut original, &mut a);
            let k = client::read_frame(&mut linked, &mut b);
            assert_eq!(rust.map(|_| ()).map_err(outcome), k.map_err(outcome));
            assert_eq!(a, b);
            assert_eq!(original.buffer(), linked.buffer());
            assert_eq!(original.get_ref().remaining, linked.get_ref().remaining);
            assert_eq!(original.get_ref().step, linked.get_ref().step);
        }
    }
    const LIMIT: usize = 16 * 1024 * 1024;
    for size in [LIMIT - 2, LIMIT - 1, LIMIT] {
        let (mut r, mut k) = (&b"\nnext"[..], &b"\nnext"[..]);
        let mut a = vec![b'a'; size];
        let mut b = a.clone();
        let expected = exact_session_host::read_reply(&mut r, &mut a);
        let got = client::read_frame(&mut k, &mut b);
        assert_eq!(got.map_err(outcome), expected.map(|_| ()).map_err(outcome));
        assert_eq!(a, b);
        assert_eq!(r, k);
    }
}
