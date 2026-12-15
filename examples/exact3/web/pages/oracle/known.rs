// Exercise the pinned KnownUrls owner directly, including retry after denial.
use std::collections::BTreeSet;
include!(env!("KNOWN_URLS"));

fn hex(s: &str) -> String {
    s.bytes().map(|b| format!("{b:02x}")).collect()
}

fn main() {
    for (initial, limit) in [(0, 1), (1, 1), (2, 1), (0, 4), (511, 512), (4094, 4096)] {
        let mut owner = KnownUrls {
            seen: BTreeSet::from(["/shell".into()]),
            concrete: initial,
            limit,
        };
        let mut rows = vec!["/shell"];
        for url in ["/shell", "/é", "/é", "/e\u{301}", "/a?q=1", "/", "/b", "/", "/b", "/shell"] {
            let (code, error) = match owner.insert(url) {
                Ok(true) => {
                    rows.push(url);
                    (1, String::new())
                }
                Ok(false) => (0, String::new()),
                Err(e) => (-1, hex(&e)),
            };
            assert_eq!(rows.len(), owner.seen.len());
            assert!(rows.iter().all(|u| owner.seen.contains(*u)));
            println!(
                "{initial} {limit} {} {code} {} {} {} {} {}",
                hex(url),
                owner.concrete,
                owner.limit.saturating_sub(owner.concrete),
                rows.len(),
                hex(&rows.concat()),
                if error.is_empty() { "-" } else { &error }
            );
        }
    }
}
