#[test]
fn ibx_origin_reference() {
    let url = "https://e\u{301}xample.com";
    let key = crate::capsec_carriers::parse_http_origin(url).unwrap();
    assert_eq!(key.host, "xn--xample-9ua.com");
    assert_eq!(
        resolve_redirect_url("https://example.net/a", "//e\u{301}xample.com").unwrap(),
        "https://xn--xample-9ua.com/"
    );
}
