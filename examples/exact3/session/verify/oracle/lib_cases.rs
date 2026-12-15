use crate::{Options, Seed};
use serde_json::json;
#[allow(dead_code)]
mod k {
    include!(concat!(env!("VFY_BUILD"), "/k_lib.rs"));
    pub fn root(s: &str) -> (u64, String) {
        let n = width(s, 0);
        (n, pattern(s, n, false, false))
    }
    pub fn missing(n: u64, short: bool) -> String {
        pattern("", n, true, short)
    }
    pub fn f(x: f32) -> String {
        number(31, x.to_bits().into())
    }
}
fn root(s: &str) -> (u64, String) {
    let n = s.split('/').filter(|p| !p.is_empty()).count() as u64;
    (
        n,
        s.split('/')
            .map(|p| {
                if p.starts_with(':') {
                    crate::facts::PARAMETER
                } else {
                    p
                }
            })
            .collect::<Vec<_>>()
            .join("/"),
    )
}
pub fn run() {
    for s in [
        "",
        "/",
        "//",
        "/:",
        "/:key/:id",
        "/a/b//c/",
        "π/:β/:/😃",
        "::",
        "id:foo",
        "a/://b",
    ] {
        let (n, url) = root(s);
        assert_eq!(k::root(s), (n, url.clone()));
        assert_eq!(
            k::missing(n, false),
            crate::facts::UNMATCHED.to_owned() + &"/x".repeat(n as usize)
        );
        assert_eq!(k::missing(n, true), crate::facts::UNMATCHED);
        println!("{}", json!([s, n, url]));
    }
    let mut z = 19u64;
    for i in 0..1_000_000 {
        z = z.wrapping_mul(6364136223846793005).wrapping_add(1);
        let s = match i % 4 {
            0 => format!("/{z}/:x//::/π"),
            1 => format!(":{z}/id:{z}/"),
            2 => format!("{}:a/{z}/:😃", char::from(z as u8)),
            _ => format!("//{z}///"),
        };
        assert_eq!(root(&s), k::root(&s), "{s:?}");
    }
    for x in [
        1.5f32,
        -0.,
        0.,
        0.1,
        123456.78,
        1e-5,
        1e-4,
        1e16,
        f32::INFINITY,
        f32::NAN,
    ] {
        assert_eq!(k::f(x), format!("{x:?}"))
    }
    let path = std::path::Path::new(env!("RUST_TREE")).join("session/verify/tests/apps");
    for (name, seed) in [
        ("url-round-trip", None),
        ("url-round-trip", Some(Seed::OmitsFact)),
        ("termination-over-bound", None),
        ("nonexistent", None),
    ] {
        let opts = Options {
            budget: 5,
            depth: 1,
            seed,
            ..Options::default()
        };
        let run = |laser: bool| {
            let app = path.join(name);
            let result = if laser {
                k::verify(&app, &opts, exact_session::built_carrier(), None)
            } else {
                crate::verify(&app, &opts, exact_session::built_carrier(), None)
            };
            result.map_err(|r| format!("{r:?}")).map(|r| {
                let mut v = json!(r);
                for group in ["claims", "properties"] {
                    for c in v[group].as_array_mut().into_iter().flatten() {
                        if let Some(x) = c.pointer_mut("/evidence/walk/elapsed_ms") {
                            *x = json!(null)
                        }
                    }
                }
                v
            })
        };
        let a = run(false);
        let b = run(true);
        if name == "url-round-trip" && seed.is_none() {
            assert!(a.is_ok())
        }
        assert_eq!(a, b, "{name}");
    }
    eprintln!("lib 1000000 patterns and 4 verification results");
}
pub fn bench() {
    use std::{hint::black_box, time::Instant};
    let s = "/item/:id/a/:b";
    eprintln!(
        "lib root capacity_rust={} capacity_k={}",
        root(s).1.capacity(),
        k::root(s).1.capacity()
    );
    let measure = |laser: bool| {
        let start = Instant::now();
        for _ in 0..32768 {
            black_box(if laser {
                k::root(black_box(s))
            } else {
                root(black_box(s))
            });
        }
        start.elapsed().as_nanos()
    };
    black_box((measure(true), measure(false)));
    for i in 0..21 {
        let a = measure(i % 2 == 1);
        let b = measure(i % 2 == 0);
        let (r, k) = if i % 2 == 0 { (a, b) } else { (b, a) };
        println!("lib {r} {k} {}", measure(false));
    }
}
