include!(env!("BINDINGS"));
include!(env!("REFERENCE"));
use std::hint::black_box;
use std::time::Instant;

fn run(k: bool, text: Option<&str>, expected: &str) -> u128 {
    let start = Instant::now();
    for _ in 0..10000 {
        let input = black_box(text);
        let result = if k {
            let mut dst = vec![0; expected.len()];
            let n = ffi::web_split_runtime(input.unwrap_or_default().as_bytes(),
                input.is_some() as u8, &mut dst).unwrap();
            assert_eq!(n, expected.len() as i64);
            String::from_utf8(dst).unwrap()
        } else {
            runtime(input)
        };
        assert_eq!(black_box(&result), expected);
    }
    start.elapsed().as_nanos()
}

fn main() {
    for text in [None, Some("function regionLibrary($c){return{}}")] {
        let expected = runtime(text);
        for i in 0..8 {
            let first = run(i%2==1, text, &expected);
            let second = run(i%2==0, text, &expected);
            let (r,k) = if i%2==0 { (first,second) } else { (second,first) };
            if i>0 { println!("{} {} {} {}", text.is_some(), expected.len(), r,k); }
        }
    }
}
