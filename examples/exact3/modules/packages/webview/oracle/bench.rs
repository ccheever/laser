mod k;
use exact_pkg_webview::artifact_jail::IosWkWebViewJail;
use std::{hint::black_box, time::Instant};
fn batch(arm: bool) -> u32 {
    let jail = IosWkWebViewJail::hardened();
    let mut accepted = 0;
    for s in [
        "data:image/png;base64,iVBORw0K",
        "https://evil.example/pixel.png",
        "data:image/svg+xml;base64,PHN2Zz4=",
        "DATA:IMAGE/GIF;BASE64,",
    ] {
        let url = black_box(s);
        accepted += u32::from(if arm {
            k::wv_ios(1, black_box(false), false, url.as_bytes()).unwrap() == 0
        } else {
            black_box(&jail).allow_subresource(url).is_ok()
        });
    }
    accepted
}
fn main() {
    assert_eq!(batch(true), batch(false));
    let arm = std::env::args().nth(1).unwrap() == "k";
    let t = Instant::now();
    let mut count = 0;
    for _ in 0..100000 {
        count += batch(black_box(arm));
    }
    assert_eq!(count, 200000);
    println!("{}", t.elapsed().as_nanos());
}
