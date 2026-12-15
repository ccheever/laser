use exact_pkg_local_server::callback::host_is_loopback;
fn main() {
    let tests = include_str!("../src/callback_tests.rs");
    let corpus = tests
        .split("let accepted = [")
        .nth(1)
        .unwrap()
        .split("let wrong:")
        .next()
        .unwrap();
    let mut hosts: Vec<_> = corpus
        .split('"')
        .skip(1)
        .step_by(2)
        .map(|s| (s.to_string(), 8123u16))
        .collect();
    for h in ["LOCALhost", "127.0.0.1", "[::1]"] {
        for (suffix, port) in [
            ("", 0),
            ("0", 0),
            ("9", 9),
            ("00008", 8),
            ("65535", 65535),
            ("65536", 0),
            ("00000000000000000001", 1),
            ("/", 0),
            (";", 0),
            ("1:2", 1),
        ] {
            hosts.push((format!("{h}:{suffix}"), port));
        }
        for end in ["!", "0", ":", "x1"] {
            hosts.push((format!("{h}{end}"), 1));
        }
    }
    let mut seed = 9137u32;
    for _ in 0..24 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let port = seed as u16;
        hosts.push((format!("localhost:{}", port ^ ((seed >> 31) as u16)), port));
    }
    for (h, p) in hosts {
        println!(
            "ls_authority(s: b{h:?}, port: {p})=={}",
            host_is_loopback(&h, p)
        );
    }
}
