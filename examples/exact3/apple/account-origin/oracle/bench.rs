use exact_apple_account_origin::wait_ns as rust;
use std::hint::black_box;
use std::time::{Duration, Instant};
mod k {
    include!(env!("AO_BINDINGS"));
}
include!(concat!(env!("AO_ORACLE"), "/adapter/wait.rs"));
type Input = (bool, Option<Instant>, Instant);
fn sample(inputs: &[Input], f: fn(bool, Option<Instant>, Instant) -> u64) -> (u128, u64) {
    let start = Instant::now();
    let mut sum = 0u64;
    for _ in 0..500 {
        for &(s, d, n) in black_box(inputs) {
            sum = sum.wrapping_add(black_box(f)(s, d, n));
        }
    }
    (start.elapsed().as_nanos(), black_box(sum))
}
fn main() {
    codecs();
    let now = Instant::now();
    let inputs: Vec<_> = (0..1024)
        .map(|i| {
            (
                i % 5 == 0,
                (i % 3 != 0).then_some(now + Duration::from_nanos(i)),
                now + Duration::from_nanos(400),
            )
        })
        .collect();
    for i in 0..24 {
        let (a, b) = if i % 2 == 0 {
            (sample(&inputs, rust), sample(&inputs, wait_ns))
        } else {
            let b = sample(&inputs, wait_ns);
            (sample(&inputs, rust), b)
        };
        let c = sample(&inputs, rust);
        assert_eq!((a.1, b.1), (c.1, c.1));
        if i >= 3 {
            println!("{} {} {}", a.0, b.0, c.0);
        }
    }
}

mod fixture {
    include!("fixture.rs.inc");
}
mod port {
    use exact_apple_account_origin::{
        decode_headers as wide_decode_headers, encode_headers as wide_encode_headers,
        read_record as wide_read_record, write_record as wide_write_record,
    };
    use exact_auth_oauth::AuthConfig;
    include!(concat!(env!("AO_ORACLE"), "/adapter/record.rs"));
    include!(concat!(env!("AO_ORACLE"), "/adapter/headers.rs"));
}

fn codecs() {
    use exact_apple_account_origin as stock;
    let cfg = fixture::config();
    let grants = vec![
        "notes.key".to_owned(),
        "other.key".to_owned(),
        "notes.key".to_owned(),
    ];
    let headers = vec![
        ("Content-Type".to_owned(), "application/json".to_owned()),
        ("X-Note".to_owned(), "café\n".to_owned()),
    ];
    let record = stock::write_record(&cfg, &grants);
    let bytes = stock::encode_headers(&headers);
    assert_eq!(port::write_record(&cfg, &grants), record);
    assert_eq!(port::encode_headers(&headers), bytes);
    assert_eq!(port::decode_headers(&bytes).unwrap(), headers);
    assert_eq!(
        port::read_record(&record).unwrap().1,
        stock::read_record(&record).unwrap().1
    );
    let trial = |is_k: bool| {
        let start = Instant::now();
        for _ in 0..1024 {
            if is_k {
                let wire = port::encode_headers(black_box(&headers));
                black_box(port::decode_headers(black_box(&wire)).unwrap());
                let text = port::write_record(black_box(&cfg), black_box(&grants));
                black_box(port::read_record(black_box(&text)).unwrap());
            } else {
                let wire = stock::encode_headers(black_box(&headers));
                black_box(stock::decode_headers(black_box(&wire)).unwrap());
                let text = stock::write_record(black_box(&cfg), black_box(&grants));
                black_box(stock::read_record(black_box(&text)).unwrap());
            }
        }
        start.elapsed().as_nanos()
    };
    for i in 0..24 {
        let (a, b) = if i % 2 == 0 {
            (trial(false), trial(true))
        } else {
            let b = trial(true);
            (trial(false), b)
        };
        let c = trial(false);
        if i >= 3 {
            println!("codecs {a} {b} {c}");
        }
    }
}
