// Built with the unmodified Rust crate and the freshly linked native K libraries.
use exact_grants::{Origin, PathPrefix};
use exact_module_door::SessionGrants;
use exact_module_schema::GrantSpec;
use serde_json::Value;
use std::collections::BTreeMap;

struct Inputs(u64);
impl Inputs {
    fn pick<'a, T>(&mut self, values: &'a [T]) -> &'a T {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        &values[self.0 as usize % values.len()]
    }
}
fn check_scope(grants: &SessionGrants, spec: &GrantSpec, raw: &str) -> bool {
    let args = BTreeMap::from([("raw".to_owned(), Value::String(raw.into()))]);
    grants.check_spec(spec, &args).is_ok()
}
fn main() {
    // The pinned release profile wraps unsigned addition.
    let mut reference = exact_module_door::ModuleDoor::new(
        1,
        u64::MAX,
        exact_module_schema::Target::Ios,
        Vec::new(),
        SessionGrants::default(),
        false,
    )
    .unwrap();
    reference.advance_generation();
    let mut state = native::host::Session::new(1).unwrap();
    state.create(0).unwrap();
    let mut msg = [0; 12];
    msg[0] = 1;
    msg[1] = u64::MAX;
    state.step(0, 80, &msg).unwrap();
    msg[1] = 0;
    assert_eq!(state.step(0, 107, &msg).unwrap(), reference.generation);
    reference.advance_generation();
    assert_eq!(state.step(0, 107, &msg).unwrap(), reference.generation);
    let mut rng = Inputs(0x5eed_cafe);
    let path_spec = GrantSpec::PathPrefix {
        capability: "p".into(),
        arg: "raw".into(),
    };
    let url_spec = GrantSpec::UrlOrigin {
        capability: "u".into(),
        arg: "raw".into(),
    };
    let mut dst = vec![0; 16384];
    let mut path_count = 0;
    let mut url_count = 0;
    let mut invalid_count = 0;
    let mut debug_count = 0;
    let mut case_count = 0;
    let prefixes = [
        "/",
        "/x",
        "app:/",
        "app:/x",
        "doc:/x",
        "home:/x",
        "bundle:/x",
        "C:/",
        "C:/x",
    ]
    .map(|raw| {
        let prefix = PathPrefix::new(raw).unwrap();
        let parts = prefix.components();
        let mut wire = parts.join("/");
        if parts.len() == 1 {
            wire.push('/');
        }
        let mut grants = SessionGrants::default();
        grants.allow_path_prefix("p", prefix);
        (grants, wire)
    });
    let origins = [
        ("https", "a", 443),
        ("http", "a", 80),
        ("ws", "a", 80),
        ("wss", "a", 443),
        ("x", "a", 65535),
        ("x", "", 0),
        ("", "a", 1),
        ("https", "[::1]", 443),
        ("HTTPS", "a", 443),
        ("https", "A", 443),
        ("https", "é", 443),
    ]
    .map(|(scheme, host, port)| {
        let mut grants = SessionGrants::default();
        grants.allow_url_origin(
            "u",
            Origin {
                scheme: scheme.into(),
                host: host.into(),
                port,
            },
        );
        (grants, scheme, host, port)
    });
    let longest = "𐀀".repeat(127) + "z";
    let longer = longest.clone() + "z";
    let mut path = String::new();
    let mut url = String::new();
    for i in 0..1_000_000 {
        let (grants, prefix) = rng.pick(&prefixes);
        path.clear();
        path.push_str(*rng.pick(&[
            "/",
            "/x",
            "app:/",
            "app:/x",
            "doc:/",
            "doc:/x",
            "home:/",
            "bundle:/",
            "C:/",
            "c:\\",
            "D:/",
            "relative",
            "\\\\?\\C:\\",
        ]));
        for _ in 0..*rng.pick(&[0, 1, 2, 3, 5, 8]) {
            path.push_str(*rng.pick(&[
                "x", "x/", "/x", "", ".", "..", "/..", "/", "//", "\\", "\n", "\0", "é", "nul",
                "COM1", "c:", "☃", &longest, &longer,
            ]));
        }
        let expected = check_scope(grants, &path_spec, &path);
        let got =
            native::door_path(prefix.as_bytes(), path.as_bytes(), &mut dst[..path.len()]).unwrap();
        assert_eq!(got, expected, "path {i}: {prefix:?} {path:?}");
        path_count += 1;
        let (grants, scheme, host, port) = rng.pick(&origins);
        url.clear();
        url.push_str(*rng.pick(&[
            *scheme, *scheme, "HTTP", "https", "wss", "", "x", "ß", "HTTP\n",
        ]));
        url.push_str(*rng.pick(&["://", "://", "://", "://", ":/", ":", ":///"]));
        url.push_str(*rng.pick(&[*host, *host, "A", "B", "a", "[::1]", "a:b", "", "é", "\0"]));
        url.push_str(*rng.pick(&[
            "",
            "",
            ":443",
            ":80",
            ":+443",
            ":65535",
            ":65536",
            ":",
            ":0",
            ":+",
            ":1",
            ":-1",
            ":00080",
            ": 80",
            ":4a",
            ":00000000000000000000443",
        ]));
        url.push_str(*rng.pick(&["", "/", "?x", "#a", ":1/", "/a://", "\n", "///"]));
        let expected = check_scope(grants, &url_spec, &url);
        let got = native::door_origin(
            url.as_bytes(),
            scheme.as_bytes(),
            host.as_bytes(),
            u32::from(*port),
        )
        .unwrap();
        assert_eq!(got, expected, "URL {i}: {scheme:?} {host:?} {port} {url:?}");
        url_count += 1;
        let raw = [
            (i & 255) as u8,
            (rng.0 >> 32) as u8,
            (rng.0 >> 8) as u8,
            0xff,
        ];
        assert!(!native::door_origin(&raw, b"https", b"a", 443).unwrap());
        assert!(!native::door_path(b"/", &raw, &mut dst).unwrap());
        assert_eq!(dependency::door_debug(&raw, &mut dst).unwrap(), u32::MAX);
        invalid_count += 1;
    }
    for scalar in 0..=0x10ffff {
        let Some(ch) = char::from_u32(scalar) else {
            continue;
        };
        let raw = ch.to_string();
        let n = dependency::door_debug(raw.as_bytes(), &mut dst).unwrap() as usize;
        assert_eq!(&dst[..n], format!("{raw:?}").as_bytes(), "U+{scalar:04x}");
        debug_count += 1;
        for (upper, mapped) in [(true, raw.to_uppercase()), (false, raw.to_lowercase())] {
            let count = native::base_case(raw.as_bytes(), upper, &mut dst).unwrap();
            assert_eq!(
                &dst[..usize::try_from(count).unwrap()],
                mapped.as_bytes(),
                "U+{scalar:04x} upper={upper}"
            );
        }
        case_count += 1;
    }
    println!("{path_count} {url_count} {invalid_count} {debug_count} {case_count}");
}
