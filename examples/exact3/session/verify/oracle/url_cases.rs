use crate::urls as r;
use exact_route::{Entry, Router, Tab};
use serde_json::json;
#[allow(dead_code)]
mod k {
    include!(concat!(env!("VFY_BUILD"), "/k_urls.rs"));
    include!("url_probe.rs");
    pub fn read(s: &str) -> Option<usize> {
        index(s)
    }
    pub fn params(s: &str) -> Vec<&str> {
        parts(s, 0).collect()
    }
    pub fn path(s: &str) -> Vec<&str> {
        parts(s, 1).collect()
    }
}
fn compare(s: &str) {
    assert_eq!(s.parse::<usize>().ok(), k::read(s), "{s:?}");
    assert_eq!(
        s.split('/')
            .filter_map(|p| p.strip_prefix(':'))
            .collect::<Vec<_>>(),
        k::params(s),
        "{s:?}"
    );
    assert_eq!(s.split('.').collect::<Vec<_>>(), k::path(s), "{s:?}");
}
pub fn run() {
    for s in [
        "",
        "0",
        "9",
        "+",
        "+0",
        "0001",
        "-1",
        " 9",
        "1.0",
        "9x",
        "π",
        "18446744073709551615",
        "18446744073709551616",
        "/:id/::",
        ":/a/:z/",
        "..x..",
    ] {
        compare(s);
        let n = s.parse::<usize>().ok();
        println!("{}", json!([s, n.is_some(), n.unwrap_or_default()]));
    }
    let mut v = 13u64;
    for i in 0..1_000_000 {
        v = v.wrapping_mul(6364136223846793005).wrapping_add(1);
        compare(&match i % 6 {
            0 => format!("+{v}"),
            1 => format!("/{v}/:a/:b.π/"),
            2 => format!("{v}00"),
            3 => format!(":./:{v}/:😄/."),
            4 => format!("..{v}.."),
            _ => format!("{}{}", char::from(v as u8), v),
        });
    }
    let compiled = exact_core_engine::Compiled::new(
        &std::path::Path::new(env!("RUST_TREE"))
            .join("session/verify/tests/apps/url-round-trip/app.contract"),
    )
    .unwrap();
    let p = compiled.plan();
    let mut entry = Entry {
        id: 0,
        name: "product".into(),
        url: "/products/7?sort=new".into(),
        tab: "shop".into(),
        params: Default::default(),
        fragment: String::new(),
    };
    entry.params.insert("id".into(), "7".into());
    let shop = Entry {
        name: "shop".into(),
        ..entry.clone()
    };
    let router = Router {
        tab: "shop".into(),
        tabs: vec![Tab {
            name: "shop".into(),
            stack: vec![shop, entry],
        }],
        next: 2,
    };
    for i in 0..9 {
        let mut b = router.clone();
        let stack = &mut b.tabs[0].stack;
        match i {
            0 => stack.clear(),
            1 => {
                stack.remove(0);
            }
            2 => b.tab = "else".into(),
            3 => stack[1].name = "unknown".into(),
            4 => stack[1].name = "shop".into(),
            5 => {
                stack[1].params.insert("id".into(), "\"α\n".into());
            }
            6 => stack[1].url = "/products/7?sort=old".into(),
            7 => {
                b.tab = "new".into();
                b.tabs[0].name = "new".into();
            }
            _ => (),
        }
        for (a, b) in [(&router, &b), (&b, &router)] {
            let x = r::oracle_location(p, a, b);
            assert_eq!(x, k::oracle_location(p, a, b), "{i}");
            if i == 8 {
                assert!(x.is_ok())
            }
        }
    }
    for x in ["open /", "bad", "open /π"] {
        let a = |f: fn(&[String], &str, &str) -> Result<String, String>| {
            f(&[x.into(), "back".into()], "nav.tab", "shop")
        };
        assert_eq!(a(r::oracle_test), a(k::oracle_test));
    }
    eprintln!("urls 1000000 paths patterns and list indices");
}
pub fn bench() {
    use std::{hint::black_box, time::Instant};
    let s = "/a/:id/β/:next/:item";
    let sample = || {
        s.split('/')
            .filter_map(|p| p.strip_prefix(':'))
            .collect::<Vec<_>>()
    };
    eprintln!(
        "urls capacity_rust={} capacity_k={}",
        sample().capacity(),
        k::params(s).capacity()
    );
    let measure = |laser: bool| {
        let start = Instant::now();
        for _ in 0..65536 {
            black_box(if laser {
                k::params(black_box(s))
            } else {
                black_box(s)
                    .split('/')
                    .filter_map(|p| p.strip_prefix(':'))
                    .collect()
            });
        }
        start.elapsed().as_nanos()
    };
    black_box((measure(true), measure(false)));
    for i in 0..21 {
        let a = measure(i % 2 == 1);
        let b = measure(i % 2 == 0);
        let (r, k) = if i % 2 == 0 { (a, b) } else { (b, a) };
        println!("urls {r} {k} {}", measure(false));
    }
}
