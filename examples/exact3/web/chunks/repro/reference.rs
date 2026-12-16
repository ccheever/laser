fn main() {
    if std::env::args().nth(1).as_deref() == Some("unsupported") {
        let msg = exact_static_web::chunk_api::session_names("const a='").unwrap_err();
        print!("{msg}");
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("diagnostic") {
        let msg = exact_static_web::chunk_api::session_names("function f(){").unwrap_err();
        print!("{msg}");
        return;
    }
    let source = r"function s(){let \u006e=0;n++}";
    let (bound, written) = exact_static_web::chunk_api::session_names(source).unwrap();
    assert_eq!(bound, ["n".to_string()].into());
    assert_eq!(written, bound);
    println!("Rust bound {bound:?}, written {written:?}");
}
