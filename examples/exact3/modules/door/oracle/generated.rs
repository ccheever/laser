// Built with the unmodified Rust crate and the freshly linked native K libraries.
use exact_grants::{Origin, PathPrefix};
use exact_module_door::SessionGrants;
use exact_module_schema::*;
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
    let installed = catalogs(&mut rng, &mut state);
    println!("{installed} {path_count} {url_count} {invalid_count} {debug_count} {case_count}");
}

// Compare K's installation of the private schema response to the
// declaration-order loan of the corresponding typed Rust SupportRow.
fn catalogs(rng: &mut Inputs, state: &mut native::host::Session) -> usize {
    use exact_module_schema::support::{DeclaredSupportStatus::*, SupportRow};
    use rows::Loan;
    let words = [
        "",
        "v",
        "\0",
        "\t\n",
        "ʳ",
        "p/k",
        "🍂",
        "0123456789abcdef",
        "b\\c",
    ];
    let mut count = 0;
    for i in 0..1_000_000 {
        let target = *rng.pick(&Target::ALL);
        let receipt_class = *rng.pick(&[
            ReceiptClass::Unattended,
            ReceiptClass::Attended,
            ReceiptClass::PeripheralRig,
        ]);
        let detail = rng.pick(&words).to_string();
        let package_id = format!("pkg{i}");
        let provider = rng.pick(&words).to_string();
        let slice = rng.pick(&words).to_string();
        let mut fields = vec![
            package_id.clone(),
            provider.clone(),
            slice.clone(),
            (target as u64).to_string(),
            (i & 1).to_string(),
            detail.clone(),
        ];
        let status = if i & 1 == 0 {
            Supported { binding: detail }
        } else {
            DeclaredRefusal { reason: detail }
        };
        let min_os = (i & 2 != 0).then(|| rng.pick(&words).to_string());
        fields.push(u8::from(min_os.is_some()).to_string());
        fields.extend(min_os.iter().cloned());
        let mut predicates = Vec::new();
        for j in 0..i % 3 {
            let field = rng.pick(&words).to_string();
            let allowed_values: Vec<_> = (0..(i + j) % 4)
                .map(|_| rng.pick(&words).to_string())
                .collect();
            fields.extend(["1".into(), field.clone(), allowed_values.len().to_string()]);
            fields.extend(allowed_values.iter().cloned());
            predicates.push(SupportPredicate {
                field,
                allowed_values,
            });
        }
        let target_schema_digest = format!("{i:064x}");
        fields.extend([
            "0".into(),
            (receipt_class as u64).to_string(),
            target_schema_digest.clone(),
        ]);
        use std::fmt::Write;
        let mut wire = String::new();
        for f in fields {
            write!(wire, "{:08x}{f}", f.len()).unwrap();
        }
        let expected = vec![SupportRow {
            package_id,
            provider,
            slice,
            target,
            status,
            min_os,
            predicates,
            receipt_class,
            target_schema_digest,
        }]
        .ms_bytes();
        state.restart();
        state.create(0).unwrap();
        state.step(0, 80, &[0; 12]).unwrap();
        assert!(state.upload(0, wire.as_bytes()).unwrap(), "{wire:?}");
        let mut received = vec![0; expected.len()];
        assert_eq!(
            state.load(0, 0, &mut received).unwrap() as usize,
            expected.len(),
            "{wire:?}"
        );
        assert_eq!(received, expected, "{wire:?}");
        state.restart();
        state.create(0).unwrap();
        state.step(0, 80, &[0; 12]).unwrap();
        let cut = 1 + (rng.0 as usize % (wire.len() - 1));
        assert!(
            !state.upload(0, &wire.as_bytes()[..cut]).unwrap(),
            "cut={cut} {wire:?}"
        );
        count += 1;
    }
    count
}
