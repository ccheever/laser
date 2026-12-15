#[path = "source.inc"]
mod source;
fn main() {
    let rows = include_str!(concat!(env!("RUST_TREE"), "/engine/cost/src/rows.contract"));
    let hello = include_str!(concat!(env!("RUST_TREE"), "/apps/hello/app.contract"));
    std::panic::set_hook(Box::new(|_| {}));
    let fs: [fn(&str) -> String; 8] = [
        source::press,
        source::scroll,
        source::parent,
        |s| source::list(s, false),
        |s| source::list(s, true),
        source::repeated,
        source::signed_nan,
        source::keyed,
    ];
    for (i, f) in fs.iter().enumerate() {
        let src = match i {
            0 => hello.to_string(),
            5 | 6 => source::list(rows, true),
            _ => rows.to_string(),
        };
        let anchors: &[&str] = match i {
            2 => &[
                "  action refresh:\n",
                "    column:\n",
                "      button press=refresh testId=\"refresh\":\n",
            ],
            3 | 4 | 7 => &["    button press=increment testId=`row-${item.id}`:\n"],
            6 => &["  action refresh:\n"],
            _ => &[],
        };
        for a in anchors {
            for s in [src.replacen(a, "", 1), format!("{src}{a}")] {
                assert!(std::panic::catch_unwind(|| f(&s)).is_err());
                println!("{}\t{}\t-", i + 1, hex(&s));
            }
        }
        for s in [
            &src,
            &src.repeat(2),
            &"".to_string(),
            &format!("α\n{src}猫"),
        ] {
            let answer = std::panic::catch_unwind(|| f(s)).ok();
            println!(
                "{}\t{}\t{}",
                i + 1,
                hex(s),
                answer.as_deref().map(hex).unwrap_or("-".into())
            );
        }
    }
}
fn hex(s: &str) -> String {
    s.bytes().map(|b| format!("{b:02x}")).collect()
}
