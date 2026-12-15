use exact_pkg_webview::artifact_jail::*;
fn lit(s: &str) -> String {
    let mut buf = String::from("b\"");
    for b in s.bytes() {
        if (32..127).contains(&b) && b != 34 && b != 92 {
            buf.push(b as char)
        } else {
            buf.push_str(&format!("\\x{b:02x}"))
        }
    }
    buf.push('"');
    buf
}
fn check(test: String) {
    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    println!("pub fn test_wv_{n}() -> bool:\n\tfacets fuel\n\t{}", test);
}
fn ios() {
    use ArtifactJailError::*;
    let mut jail = IosWkWebViewJail::hardened();
    for crash in [false, true] {
        if crash {
            jail.on_web_content_process_terminated()
        }
        check(format!(
            "return wv_ios(op: 3, quarantined: {crash}, main_frame: false, url: b\"\")==1"
        ));
        let mut urls = vec![
            "about:blank",
            "https://evil.example/steal",
            "myapp://internal",
            "https://evil.example/pixel.png",
            "data:image/svg+xml;base64,PHN2Zz4=",
            "data:image/png;base64,iVBORw0K",
            "DATA:IMAGE/Jpeg;BASE64,",
            "data:image/webp;base64,",
            "data:image/gif;base64,",
            "data:image/gif;base64",
            "about:blank?",
            "",
        ];
        let mut seed = 103u32;
        let mut random = vec![];
        for _ in 0..12 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let mut s = "data:image/png;base64,".as_bytes().to_vec();
            s[seed as usize % 22] ^= 32;
            random.push(String::from_utf8(s).unwrap());
        }
        urls.extend(random.iter().map(String::as_str));
        for (op, main, url) in urls
            .into_iter()
            .flat_map(|u| [(0, false, u), (1, false, u)])
            .chain([(2, false, ""), (2, true, "")])
        {
            let r = match op {
                0 => jail.decide_policy_for_navigation(url),
                1 => jail.allow_subresource(url),
                _ => jail.verify_script_message(main),
            };
            let tag = match r {
                Ok(()) => 0,
                Err(NavigationRefused(s)) if s == url => 4,
                Err(NetworkEgressBlocked(s)) if s == url => 5,
                Err(NonMainFrameRefused) => 6,
                Err(QuarantinedAfterCrash) => 14,
                _ => panic!(),
            };
            check(format!(
                "return wv_ios(op: {op}, quarantined: {crash}, main_frame: {main}, url: {})=={tag}",
                lit(url)
            ));
        }
    }
}
fn main() {
    ios();
}
