include!(env!("BINDINGS"));
fn main() {
    let input = std::fs::read(std::env::args_os().nth(1).unwrap()).unwrap();
    let mut at = 0;
    let mut w = vec![0; 8_000_000];
    let mut b = vec![0; 12_000_000];
    let mut count = 0;
    while at < input.len() {
        let [s, words, text, expected, checks] = std::array::from_fn(|_| {
            let size = u32::from_le_bytes(input[at..at + 4].try_into().unwrap()) as usize;
            at += 4;
            at += size;
            &input[at - size..at]
        });
        let result = fetch_replay(s, words, text, expected, checks, &mut w, &mut b);
        assert_eq!(result, Ok(0), "case {count}");
        count += 1;
    }
    assert!(count > 0);
    println!("{count}");
}
