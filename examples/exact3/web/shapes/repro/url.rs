fn main() {
    let base=url::Url::parse("https://markup.invalid/").unwrap();
    assert!(base.join("https://[::1]/").is_ok());
    assert!(base.join("https://[::g]/").is_err());
    for href in ["https://user@example.com/", "mailto://user@example.com/", "mailto://example.com/"] {
        assert_eq!(base.join(href).unwrap().scheme(), href.split_once(':').unwrap().0);
    }
    println!("Rust accepted all three authority references");
    println!("IPv6 references differed at URL resolution");
}
