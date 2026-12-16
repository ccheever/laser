use exact_loop::owners::Owners;
use std::hint::black_box;

mod k {
    include!(concat!(env!("POLICY_BUILD"), "/abi/policy.rs"));
}

fn main() {
    let table = Owners::parse(include_str!(concat!(env!("RUST_TREE"), "/owners.toml"))).unwrap();
    let mut pool = String::new();
    let mut paths = Vec::new();
    for row in &table.owner {
        paths.push((pool.len() as u64) << 32 | row.path.len() as u64);
        pool.push_str(&row.path);
    }
    let mut cases = vec![
        "web/src/lib.rs",
        "host/svg-file/src/lib.rs",
        "unowned/path",
        "pieces.toml",
        "host",
        "",
        "webbed",
        "host/svg-file",
        "host/svg-file/",
    ];
    let mut seed = 913u32;
    for _ in 0..24 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        cases.push(&table.owner[seed as usize % paths.len()].path);
    }
    let stock = |s: &str| {
        table.row(s).map_or(u32::MAX, |r| unsafe {
            (r as *const exact_loop::owners::Owner).offset_from(table.owner.as_ptr()) as u32
        })
    };
    let port = |s: &str| k::lo_policy_row(&paths, pool.as_bytes(), s.as_bytes()).unwrap();
    if std::env::args().nth(1).as_deref() == Some("tree") {
        let names = std::fs::read("index").unwrap();
        let paths = std::str::from_utf8(&names)
            .unwrap()
            .split_terminator('\0')
            .filter(|s| !s.is_empty());
        assert!(table.coverage(paths.clone()).is_empty());
        for s in paths {
            let id = stock(s);
            assert_eq!(id, port(s));
            println!("{id}\t{s}");
        }
    } else if std::env::args().nth(1).as_deref() == Some("bench") {
        println!("sample,rust_ns,k_ns,queries,path_words,path_bytes");
        for i in 0..11 {
            let time = |f: &dyn Fn(&str) -> u32| {
                let t = std::time::Instant::now();
                let mut sum = 0u64;
                for s in cases.iter().cycle().take(33000) {
                    sum += black_box(f(black_box(s))) as u64;
                }
                (t.elapsed().as_nanos(), sum)
            };
            let (a, b) = if i % 2 == 0 {
                (time(&stock), time(&port))
            } else {
                let b = time(&port);
                (time(&stock), b)
            };
            assert_eq!(a.1, b.1);
            println!("{i},{},{},33000,{},{}", a.0, b.0, paths.len(), pool.len());
        }
    } else {
        println!("{pool}\n{paths:?}");
        for s in cases {
            println!("{}\t{s}", stock(s));
            assert_eq!(stock(s), port(s));
        }
    }
}
