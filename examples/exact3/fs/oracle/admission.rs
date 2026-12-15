// Exercise the typed grant boundary. No operation here performs I/O.
use exact_grants::{Grant, GrantSet, Operation, Origin};

fn main() {
    let seed = 0x7ab5eec1u32;
    let mut state = seed;
    let mut next = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        (state >> 8) as usize
    };
    let words = [
        "",
        "hi",
        "ho",
        ",",
        "hi,ho",
        "\0",
        "hi\0ho",
        "é",
        "x/y",
        "00000004test",
    ];
    let hosts = [
        "localhost",
        "127.0.0.1",
        "::1",
        "10.0.0.1",
        "local",
        "lab.local",
        "example.org",
        "xn--bcher-kva.example",
        "a.example.org",
        "A.Example.org",
        "",
        "é",
    ];
    let mut count = 0;
    let mut granted = 0;
    for i in 0..1_000_000 {
        let (grant, op) = if i % 2 == 0 {
            let first = words[next() % words.len()];
            let second = words[next() % words.len()];
            let name = match next() % 4 {
                0 => first.into(),
                1 => second.into(),
                2 => format!("{first},{second}"),
                _ => words[next() % words.len()].into(),
            };
            (
                Grant::NativeModule {
                    module: "test".into(),
                    ops: Some([first.into(), second.into()].into()),
                },
                Operation::NativeModule {
                    module: "test".into(),
                    op: name,
                },
            )
        } else {
            let mut host = hosts[next() % hosts.len()].to_owned();
            if i % 4096 == 1 {
                host = "é".repeat(next() % 5001) + ".example.org";
            }
            let origin = Origin {
                scheme: "https".into(),
                host,
                port: 443,
            };
            let grant = match next() % 4 {
                0 => Grant::FetchLocalNetwork { loopback: false },
                1 => Grant::FetchLocalNetwork { loopback: true },
                2 => Grant::FetchSubdomains(Origin::new("https", "example.org", 443)),
                _ => Grant::Fetch(Origin::new(&origin.scheme, &origin.host, origin.port)),
            };
            (grant, Operation::Fetch { origin })
        };
        let g = GrantSet::none().with(grant);
        let expected = exact_fs::admit(&g, &op);
        let actual = adapter::admit(&g, &op);
        if expected.is_ok() {
            granted += 1;
        }
        assert_eq!(
            expected.err().map(|e| e.to_string()),
            actual.err().map(|e| e.to_string()),
            "{i} {g:?} {op:?}"
        );
        count += 1;
    }
    assert!(granted > 0 && granted < count);
    println!("seed {seed} cases {count} admitted {granted}");
}
