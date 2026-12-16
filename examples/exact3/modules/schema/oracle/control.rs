// The builder substitutes exactly one binding call. Both arms call K.
// The negative arm discards its successful answer and substitutes the
// bytes freshly checked against unmodified Rust for this same input.
fn main() {
    let s = include_bytes!("control-input").as_slice();
    let rust = include_bytes!("control-answer").as_slice();
    let bypass = std::env::args_os().nth(1).is_some();
    let mut capacity = s.len().max(128);
    loop {
        let mut work = vec![0_u8;capacity];
        let mut tape = vec![0_u32;capacity];
        let mut cache = vec![0_u8;capacity];
        let mut dst = vec![0_u8;capacity];
        let status = BINDING.expect("K binding trap");
        if status == -1 {
            let next = capacity.saturating_mul(2).min(u32::MAX as usize);
            assert!(next>capacity);
            capacity=next;
            continue;
        }
        let answer = if bypass {Some(rust)} else if status>=0 {
            Some(&dst[..status as usize])
        } else {None};
        if answer == Some(rust) {std::process::exit(42);}
        break;
    }
}
