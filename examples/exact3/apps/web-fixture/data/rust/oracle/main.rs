include!(env!("BENCH"));
#[path = "adapter/lib.rs"]
mod k;
include!(concat!(
    env!("RUST_TREE"),
    "/apps/web-fixture/data/rust/src/lib.rs"
));
fn query(k: bool, s: &str, args: &[Value]) -> (u64, String) {
    let v = if k {
        k::Letters.query(s, args)
    } else {
        Letters.query(s, args)
    };
    match v {
        Ok(Value::Number(x)) => {
            assert_eq!(x.to_bits(), (x as u32 as f64).to_bits());
            (x as u64, String::new())
        }
        Err(DataError::UnknownSource(t)) => ((1 << 32) | t.len() as u64, t),
        Err(DataError::BadArguments(t)) => ((2 << 32) | t.len() as u64, t),
        _ => panic!("bad result"),
    }
}
fn main() {
    let sources = [
        "countLetters",
        "countOtherLetters",
        "",
        "countLetters!",
        "countOtherLetterx",
        "countLetters\0",
        "🚌",
        "countLetterx",
    ];
    let args = [
        vec![],
        vec![Value::Unit],
        vec![Value::str("")],
        vec![Value::str("a")],
        vec![Value::str("🚆aabBéa\0b🚲aabba𐐷")],
        vec![Value::str("a"), Value::Bool(true)],
    ];
    let arg = std::env::args().nth(1);
    if arg.is_none() {
        for (i, s) in sources.iter().enumerate() {
            for (j, a) in args.iter().enumerate() {
                let (value, msg) = query(false, s, a);
                let t = a.first().and_then(Value::as_str);
                println!("pub fn test_wf_{i}_{j}() -> bool:\n  return wf_case(s:{},argc:{},string_arg:{},t:{},expected:{value},msg:{})",bytes(s),a.len(),t.is_some(),bytes(t.unwrap_or("")),bytes(&msg));
            }
        }
    } else if arg.as_deref() == Some("compare") {
        let skip = std::env::var_os("SKIP_K").is_some();
        let mut count = 0;
        for i in 0..generated(1000000) {
            let x = i.wrapping_mul(2654435761);
            let s = sources[if x % 4 < 2 {
                (x % 2) as usize
            } else {
                (x >> 10) as usize % sources.len()
            }];
            let t = format!("{x:x}ba{}a", char::from_u32(x % 0x110000).unwrap_or('�'));
            let a = [Value::str(&t)];
            let a = if x & 8 != 0 {
                &a[..]
            } else {
                &args[(x >> 5) as usize % args.len()]
            };
            let actual = if skip {
                (0, String::new())
            } else {
                query(true, s, a)
            };
            assert_eq!(query(false, s, a), r9_answer(actual, || query(false,s,a)), "{s} {a:?}");
            count += 1;
        }
        assert_eq!(exact_logic_abi(), r9_answer(k::ffi::wf_export(0, 0, 0, 0).unwrap(), || exact_logic_abi()));
        assert_eq!(
            exact_logic_stateless(),
            r9_answer(k::ffi::wf_export(1, 1, 0, 0).unwrap(), || exact_logic_stateless())
        );
        println!("matched {count} calls");
    } else {
        bench(100000, |k, i| {
            std::hint::black_box(query(k, sources[i % 2], &args[4]));
        });
    }
}
