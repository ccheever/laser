include!("abi/grant_text.rs");
use contract::CompileError;
use std::hint::black_box;

fn sample(k: bool, e: &CompileError) -> (u128, i64) {
    let start = std::time::Instant::now();
    let mut total = 0;
    for _ in 0..200_000 {
        let d = black_box(e);
        total += if k {
            cli_compile_error_auth_required_construct(d.id.as_bytes(), d.message.as_bytes())
                .unwrap()
        } else {
            d.auth_required_construct()
                .map_or(-1, |s| (d.message.len() - s.len()) as i64)
        };
    }
    (start.elapsed().as_nanos(), total)
}

fn main() {
    let e = CompileError {
        pass: "app",
        id: "app-auth-required".into(),
        message: "Add an `auth` block to app.json with `kind: oauth2-pkce` for `exactAccount`"
            .into(),
        span: Default::default(),
        file: None,
        related: Box::new([]),
    };
    println!(
        "input_bytes={} result=borrowed_offset heap_bytes_per_lookup=0",
        e.id.len() + e.message.len()
    );
    println!("pair rust_ns k_ns rust_control_ns checksum");
    for i in 0..10 {
        let first = sample(i % 2 == 1, &e);
        let second = sample(i % 2 == 0, &e);
        let control = sample(false, &e);
        let (r, k) = if i % 2 == 0 {
            (first, second)
        } else {
            (second, first)
        };
        assert_eq!(r.1, k.1);
        assert_eq!(r.1, control.1);
        if i > 0 {
            println!("{i} {} {} {} {}", r.0, k.0, control.0, r.1);
        }
    }
}
