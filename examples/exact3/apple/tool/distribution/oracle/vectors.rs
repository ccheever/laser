use exact_apple_tool::build::delivery;
use serde_json::json;
use std::fs;

fn main() {
    let mut seed = 0x1172_0014u32;
    let mut bytes = |n: usize| -> Vec<u8> {
        (0..n)
            .map(|_| {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                seed as u8
            })
            .collect()
    };
    let mut cases = vec![];
    let mut run =
        |enabled: bool, name: &str, plan: &[u8], ibc: Option<&[u8]>, exls: Option<&[u8]>| {
            let temp = tempfile::tempdir().unwrap();
            let bundle = temp.path();
            let canonical = enabled.then_some(&b"{}"[..]);
            delivery::record(bundle, canonical, name, plan, ibc, exls).unwrap();
            assert_eq!(
                fs::read(bundle.join("delivery.json")).ok().as_deref(),
                canonical
            );
            let assets = fs::read(bundle.join("delivery-assets.json")).ok();
            assert_eq!(assets.is_some(), enabled);
            cases.push(json!([
                enabled,
                name,
                plan,
                ibc,
                exls,
                assets.unwrap_or_default()
            ]));
        };
    run(false, "hello.plan", b"plan", None, None);
    run(true, "hello.plan", b"plan", None, None);
    run(
        true,
        "hello.plan",
        b"plan",
        Some(b"IBC2-payload"),
        Some(b"EXLS-bytes"),
    );
    run(true, "origin.plan", b"envelope", None, None);
    for (i, name) in [
        "",
        "a",
        "app.ibc",
        "launch.exls",
        "z",
        "é\n\t\u{8}\u{c}\r\0\"\\",
        "app.ibc2",
        "z💡",
    ]
    .iter()
    .enumerate()
    {
        let plan = bytes([0, 1, 55, 56, 63, 64, 65, 128][i]);
        for bits in 0..4 {
            run(
                true,
                name,
                &plan,
                (bits & 1 != 0).then_some(&[]),
                (bits & 2 != 0).then_some(&bytes(i)),
            );
        }
    }
    println!("{}", json!(cases));
}
