// Token fields and spans use the upstream syntax oracle's wire format.
fn main() {
    for s in include!("account_sources.rs") {
        let mut bytes = vec![];
        record(s, Span::point(1, 1), &mut bytes);
        println!(
            "{}",
            bytes.iter().map(|x| format!("{x:02x}")).collect::<String>()
        );
    }
}
