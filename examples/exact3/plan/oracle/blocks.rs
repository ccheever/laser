mod k {
    include!(env!("PLAN_BINDINGS"));
}

fn main() {
    let tape = std::fs::read("blocks.bin").unwrap();
    let mut pos = 0;
    let mut total = 0;
    while pos < tape.len() {
        let kind = u32::from(tape[pos]);
        let count = u32::from_le_bytes(tape[pos+1..pos+5].try_into().unwrap());
        let n = u32::from_le_bytes(tape[pos+5..pos+9].try_into().unwrap()) as usize;
        pos += 9;
        let ok = k::plan_env_blocks(&tape[pos..pos+n], kind, count).unwrap();
        assert!(ok, "offset {pos}, {n} bytes, form {kind}");
        total += count;
        pos += n;
    }
    assert_eq!(total, 251);
    println!("declarations matched {total}");
}
