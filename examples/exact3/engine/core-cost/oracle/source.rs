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
