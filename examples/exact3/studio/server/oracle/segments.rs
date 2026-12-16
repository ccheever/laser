fn main() {
    let mut names = [
        "",
        ".",
        "..",
        "...",
        ".a",
        "a.",
        "/",
        "\\",
        "a\0",
        "a/b",
        "é",
        "index.html",
        "local.fifo",
        "escape.txt",
        "assets",
        "secret.txt",
        "bad.html",
        "404.html",
    ]
    .map(str::to_owned)
    .to_vec();
    let mut seed = 714255u32;
    for n in 0..32 {
        names.push(
            (0..n)
                .map(|_| {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    char::from((seed >> 25) as u8)
                })
                .collect(),
        );
    }
    for name in names {
        let data: String = name.bytes().map(|b| format!("\\x{b:02x}")).collect();
        println!("{}\t{}", data, is_safe_segment(&name));
    }
}
