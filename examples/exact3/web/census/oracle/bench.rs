// Include the unchanged method from the pinned crate for this isolated microbenchmark.
include!(env!("RUST_METHOD"));
include!(env!("BINDINGS"));

fn main() {
    use std::hint::black_box;
    let arm = std::env::args().nth(1).unwrap();
    let start = std::time::Instant::now();
    let mut total = 0u64;
    for _ in 0..250000 {
        for count in [0, 1, 2, u32::MAX] {
            let answer = if arm == "rust" {
                one_handler(black_box(count))
            } else {
                let mut dst = [0; 32];
                let n = web_census_one_handler(black_box(count), &mut dst).unwrap();
                match n {
                    0 => Ok(()),
                    n => Err(String::from_utf8(dst[..usize::try_from(n).unwrap()].to_vec()).unwrap()),
                }
            };
            if let Err(text) = black_box(answer) {
                assert_eq!(text, "one handler per node is required");
                total += text.len() as u64;
            }
        }
    }
    assert_eq!(total, 16000000);
    println!("{}", start.elapsed().as_nanos());
}
