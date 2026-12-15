include!(env!("VALID_ROOT"));

fn main() {
    let fixture = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let mut roots = vec!["", "_", "_0-9", "0", "-", "é", "Aé", "9abc", "Az_Z-", "z0", "a\0"];
    for part in fixture.split("fragment: Some(\"").skip(1) {
        roots.push(part.split('"').next().unwrap());
    }
    for name in roots {
        println!("{} {}", hex(name.as_bytes()), valid_root(name));
    }
    let mut seed = 314159u32;
    for i in 0..128 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let a = [i];
        let b = [b'A', i, (seed % 128) as u8];
        for bytes in [&a[..], &[b'A', i], &b] {
            println!("{} {}", hex(bytes), valid_root(std::str::from_utf8(bytes).unwrap()));
        }
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
