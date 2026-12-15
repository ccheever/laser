use exact_builtins_parity::*;
const ROUNDS: usize = 100000;
fn once(k_arm: bool) -> bool {
    let p = std::hint::black_box(SharePayload {
        title: Some("Chart".into()),
        text: Some("Snapshot".into()),
        url: Some("https://example.com/chart".into()),
        png_bytes: Some(b"\x89PNG\r\n\x1a\n".to_vec()),
    });
    if k_arm {
        k::bi_share(
            p.title.as_ref().unwrap().as_bytes(),
            p.text.as_ref().unwrap().as_bytes(),
            p.url.as_ref().unwrap().as_bytes(),
            p.png_bytes.as_deref().unwrap(),
            3,
        )
        .unwrap()
            == 0
    } else {
        validate_share_payload(&p).is_ok()
    }
}
