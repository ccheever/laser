// Both libraries run in one process, with separately timed calls and equal outputs.
use std::time::Instant;
fn compare(s: &str, name: &str, chunks: bool) {
    let t = Instant::now();
    if chunks {
        let a = stock::segments(s, 0);
        let mid = Instant::now();
        let b = port::segments(s, 0);
        let end = Instant::now();
        assert_eq!(format!("{a:?}"), format!("{b:?}"));
        println!(
            "matched {name} {} bytes segments Rust {} us K {} us",
            s.len(),
            (mid - t).as_micros(),
            (end - mid).as_micros()
        );
    } else {
        let a = stock::style(s, None);
        let mid = Instant::now();
        let b = port::style(s, None);
        let end = Instant::now();
        assert_eq!(format!("{a:?}"), format!("{b:?}"));
        println!(
            "matched {name} {} bytes style Rust {} us K {} us",
            s.len(),
            (mid - t).as_micros(),
            (end - mid).as_micros()
        );
    }
}
fn main() {
    for n in [8_506_923, 9_000_000] {
        let text = "a".repeat(n);
        compare(&text, "large", n == 9_000_000);
    }
    if std::env::args().nth(1).as_deref() != Some("time") {
        return;
    }
    for n in [1000, 10_000, 100_000] {
        for (name, part) in [
            ("pipes", "|"),
            ("stars", "*"),
            ("ticks", "\x60"),
            ("prose", "a word "),
        ] {
            let text = part.repeat(n / part.len());
            compare(&text, name, true);
            compare(&text, name, false);
        }
        compare(
            &("*a ".repeat(n / 6) + &"b* ".repeat(n / 6)),
            "emphasis",
            false,
        );
    }
}
