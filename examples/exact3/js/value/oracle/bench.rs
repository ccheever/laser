use std::hint::black_box;
use std::time::Instant;

fn main() {
    let s = br#"{"value":[{"name":"a\n","count":1.25,"enabled":true},null,-0],"tag":0}"#;
    let expected = exact_js_value::json::parse(s).unwrap().text();
    let mut dst = [0u8; 512];
    let mut run = |k_side: bool| {
        let now = Instant::now();
        for _ in 0..10000 {
            if k_side {
                let n = k::jv_json(black_box(s), &mut dst).unwrap();
                assert_eq!(dst[0], 0);
                assert_eq!(&dst[1..n as usize], expected.as_bytes());
            } else {
                let j = exact_js_value::json::parse(black_box(s)).unwrap();
                assert_eq!(j.text(), expected);
            }
        }
        now.elapsed().as_nanos()
    };
    println!("mixed JSON parse and compact write, 10000 calls, Rust ns,K ns");
    for i in 0..3 {
        let (r, k) = if i % 2 == 0 {
            (run(false), run(true))
        } else {
            let k = run(true);
            (run(false), k)
        };
        println!("{r},{k}");
    }
}
