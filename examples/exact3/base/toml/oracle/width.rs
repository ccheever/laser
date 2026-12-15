use std::time::Instant;
mod k {
    include!(env!("BINDINGS"));
}

fn main() {
    println!("keys,mode,round,parse_us,lookup_us");
    for width in [1000, 4000, 16000, 32000] {
        let keys: Vec<_> = (0..width)
            .map(|i| format!("k{:08}", (i * 7919) % width))
            .collect();
        let doc = keys.iter().map(|k| format!("{k}=1\n")).collect::<String>();
        let mut e = vec![0; (width + 1) * 16];
        let mut t = vec![0; doc.len()];
        for (mode, read) in [
            (
                "source",
                k::base_toml as fn(&[u8], &mut [u32], &mut [u8]) -> _,
            ),
            ("sorted", k::base_toml_sorted),
        ] {
            for round in 0..3 {
                let start = Instant::now();
                let used = read(doc.as_bytes(), &mut e, &mut t).unwrap();
                assert!(used > 0);
                let parse = start.elapsed();
                let start = Instant::now();
                for name in &keys {
                    let at = k::base_toml_get(&e[..used as usize], &t, 0, name.as_bytes()).unwrap();
                    assert_ne!(at, 0);
                    assert_eq!(e[at as usize + 8], 1);
                }
                println!(
                    "{width},{mode},{round},{},{}",
                    parse.as_micros(),
                    start.elapsed().as_micros()
                );
            }
        }
    }
}
