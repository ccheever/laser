use contract_lower::controls::{accept_tokens, media_accept};
fn hex(s: &str) -> String {
    s.bytes().map(|b| format!("{b:02x}")).collect()
}
fn emit(s: &str) {
    println!(
        "{}\t{}\t{}",
        hex(s),
        hex(&accept_tokens(s).join(",")),
        media_accept(s)
    );
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("--public") {
        let list = " Image/PNG, .PDF";
        let media = "video/*";
        println!("39\t{}\t{}", hex(list), hex(&accept_tokens(list).join(",")));
        println!("40\t{}\t{:02x}", hex(media), u8::from(media_accept(media)));
        println!(
            "41\t\t{:02x}",
            u8::from(contract_lower::Profile::default() == contract_lower::Profile::Terminal)
        );
        return;
    }
    for s in [
        "",
        "  ",
        ",",
        "x",
        "IMAGE/*, ,, .PDF , Image/a\0B,视频/É ",
        "\u{0085}\u{2002}X\u{3000}",
        "image/",
        "video",
        "image/*",
        "video/Az0*.+-_",
        "image/a/b",
        "Image/gif",
        "audio/mp3",
        "image/é",
        "video/?",
        "video/@",
        "image/[",
    ] {
        emit(s);
    }
    for b in 0..=127u8 {
        emit(&format!("image/{}", char::from(b)))
    }
    let mut x = 541u32;
    for _ in 0..64 {
        let mut s = String::new();
        for _ in 0..23 {
            x = x.wrapping_mul(1664525).wrapping_add(1013904223);
            s.push(char::from(b" ,Aa\t-0Z/.*+"[x as usize % 12]));
        }
        emit(&s);
    }
}
