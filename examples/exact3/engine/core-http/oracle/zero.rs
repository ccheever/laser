// Compare the build-profile-dependent usize subtraction in Tokens::string.
#[test]
fn zero_credit() {
    use exact_core_http::Tokens;
    for s in ["", "x", "  \"label\"", "\"unfinished", "\"\""] {
        let answer = std::panic::catch_unwind(|| {
            let mut t = Tokens::new(s.bytes(), 0);
            (t.string_bounded(12), t.peek())
        });
        match answer {
            Ok(v) => println!("ZERO {s:?} {v:?}"),
            Err(_) => println!("ZERO {s:?} panic"),
        }
    }
}
