include!("abi/entries.rs");

fn word(data: &mut &[u8]) -> u32 {
    u32::from_le_bytes(data.split_off(..4).unwrap().try_into().unwrap())
}

fn main() {
    let data = std::fs::read("frames").unwrap();
    let mut rest = &data[..];
    let mut cases = 0;
    while !rest.is_empty() {
        let op = word(&mut rest);
        let len = word(&mut rest) as usize;
        let size = word(&mut rest) as usize;
        let an = word(&mut rest) as usize;
        let cn = word(&mut rest) as usize;
        let a = rest.split_off(..an).unwrap();
        let c = rest.split_off(..cn).unwrap();
        let input = rest.split_off(..len).unwrap();
        let wanted = rest.split_off(..size).unwrap();
        let mut b = vec![0; len];
        let mut d = vec![0; size.max(128)];
        let n = cli_manifest_query(op, input, a, c, b"", false, &mut b, &mut d).unwrap();
        assert_eq!(
            n,
            size as i64,
            "case {cases}, input {}",
            String::from_utf8_lossy(input)
        );
        assert_eq!(&d[..size], wanted, "case {cases}");
        if size > 0 {
            let short = cli_manifest_query(op, input, a, c, b"", false, &mut b, &mut d[..size - 1])
                .unwrap();
            assert_eq!(short, -1, "short output at case {cases}");
        }
        cases += 1;
    }
    println!("{cases} matched");
}
