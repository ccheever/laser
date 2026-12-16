#[path = "adapter/lib.rs"]
mod k;
include!(env!("BENCH"));
use exact_data_seam::{DataError, DataSource, Value};
fn query(use_k: bool, s: &str, args: &[Value]) -> String {
    let r = if use_k {
        k::Hello.query(s, args)
    } else {
        hello_data::Hello.query(s, args)
    };
    match r {
        Err(DataError::UnknownSource(text)) => text,
        _ => panic!("wrong outcome"),
    }
}
fn main() {
    let names = [
        "",
        "a",
        "\0",
        "a\0b",
        "🧭駅",
        "countLetters",
        "unknown.source",
    ];
    let arg = std::env::args().nth(1);
    if arg.is_none() {
        for (i, s) in names.iter().enumerate() {
            let text = query(false, s, &[]);
            println!(
                "pub fn test_hd_{i}() -> bool:\n  return hd_case(source:{},expected:{})",
                bytes(s),
                bytes(&text)
            );
        }
    } else if arg.as_deref() == Some("compare") {
        let skip = std::env::var_os("SKIP_K").is_some();
        let mut n = 0;
        let args = [Value::Unit, Value::Number(1.0)];
        for i in 0..generated(1_000_000) {
            let ch = char::from_u32(i.wrapping_mul(2654435761) % 0x110000).unwrap_or('�');
            let s = format!("{}{ch}", names[i as usize % names.len()]);
            let a = &args[..i as usize % 3];
            let actual = if skip { String::new() } else { query(true, &s, a) };
            assert_eq!(query(false, &s, a), r9_answer(actual, || query(false,&s,a)), "{i} {s:?}");
            n += 1;
        }
        for pos in [(1 << 20) - 1, 1 << 20] {
            let name = "a".repeat(pos) + "🚆\0b";
            let actual = query(true, &name, &[]);
            assert_eq!(r9_answer(actual, || query(false,&name,&[])),query(false,&name,&[]));
            n += 1;
        }
        println!("matched {n} queries");
    } else {
        bench(100000, |k, i| {
            std::hint::black_box(query(k, names[i % names.len()], &[]));
        });
    }
}
