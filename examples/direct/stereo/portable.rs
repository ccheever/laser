// Invoke the native public K wrapper independently of the machine trial.
include!("original/stereo.rs");

fn words(s: &str) -> Vec<u32> {
    let items = s.strip_prefix('[').unwrap().strip_suffix(']').unwrap();
    if items.is_empty() {
        return vec![];
    }
    items.split(',').map(|v| v.parse().unwrap()).collect()
}

fn main() {
    let data = std::fs::read_to_string("stereo.cases").unwrap();
    let mut cases = 0;
    for (i, line) in data.lines().enumerate() {
        let parts: Vec<_> = line.split_ascii_whitespace().collect();
        let [src, dst, mode, "=>", status, expected] = parts[..] else {
            panic!("input line {}", i + 1);
        };
        let src = words(src);
        let mut dst = words(dst);
        #[cfg(controls)]
        for f in [controls::safe, controls::neon] {
            let mut output = dst.clone();
            let result = f(&src, &mut output, mode.parse().unwrap());
            assert_eq!(result, status.parse::<u32>().unwrap());
            assert_eq!(output, words(expected));
        }
        let result = shape(&src, &mut dst, mode.parse().unwrap()).unwrap();
        assert_eq!(
            result,
            status.parse::<u32>().unwrap(),
            "status line {}",
            i + 1
        );
        assert_eq!(dst, words(expected), "output line {}", i + 1);
        cases += 1;
    }
    assert_eq!(cases, 128);
    println!("Native K shape passed all {cases} cases");
}
