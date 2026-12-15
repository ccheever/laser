mod k {
    include!(env!("PLAN_BINDINGS"));
}

fn word(input: &mut &[u8]) -> u32 {
    let (a, b) = input.split_at(4);
    *input = b;
    u32::from_le_bytes(a.try_into().unwrap())
}

fn main() {
    let cases = std::fs::read("entry.bin").unwrap();
    let mut left = cases.as_slice();
    let mut entries = 0;
    while !left.is_empty() {
        let n = word(&mut left) as usize;
        assert_eq!(k::plan_entry_identifier(&left[..n]).unwrap(), left[n] != 0);
        left = &left[n + 1..];
        entries += 1;
    }
    let cases = std::fs::read("read.bin").unwrap();
    let mut left = cases.as_slice();
    let mut reads = 0;
    let mut data = vec![];
    while !left.is_empty() {
        let size = word(&mut left) as usize;
        let saved = word(&mut left) as usize;
        let op = word(&mut left);
        let n = word(&mut left);
        let sticky = word(&mut left) != 0;
        data.clear();
        data.extend_from_slice(&left[..saved]);
        data.resize(size, 0);
        left = &left[saved..];
        let mut trace = [u64::MAX; 15];
        assert!(k::plan_probe_read(&data, op, n, sticky, &mut trace).unwrap());
        for v in trace {
            assert_eq!(v.to_le_bytes(), &left[..8], "reader {reads}");
            left = &left[8..];
        }
        reads += 1;
    }
    println!("native entry matched {entries}");
    println!("native reader matched {reads}");
}
