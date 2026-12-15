fn main() {
    let base=url::Url::parse("https://markup.invalid/").unwrap();
    assert!(base.join("https://[::1]/").is_ok());
    assert!(base.join("https://[::g]/").is_err());
    println!("IPv6 references differed at URL resolution");
}
