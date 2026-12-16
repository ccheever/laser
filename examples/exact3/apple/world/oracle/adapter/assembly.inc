fn aw_stash_bytes(bytes: &mut Vec<u8>, size: u64, text: &str) {
    bytes.resize(size as usize, 0);
    aw_copy_bytes(bytes, text.as_bytes());
}

fn aw_copy_bytes(bytes: &mut [u8], source: &[u8]) {
    let mut copied = 0;
    loop {
        let loan = k::aw_loan(bytes.len() as u64, copied).unwrap();
        if loan.n == 0 { break; }
        let start = loan.at as usize;
        let stop = start + loan.n as usize;
        let n = k::aw_stash(&source[start..stop], &mut bytes[start..stop]).unwrap();
        assert_eq!(n, loan.n);
        copied += u64::from(n);
    }
}

fn aw_assemble(save: bool, parts: [&[u8]; 3]) -> Vec<u8> {
    let [a, b, c] = parts.map(|x| x.len());
    let mut bytes = vec![0; a + b + c];
    let mut used = 0;
    let mut step = 0;
    loop {
        let part = k::aw_piece(save, step, a as u64, b as u64, c as u64).unwrap();
        if part.slot == 0 { break; }
        let src = parts[part.slot as usize - 1];
        let start = part.at as usize;
        let len = part.n as usize;
        aw_copy_bytes(&mut bytes[used..used + len], &src[start..start + len]);
        used += len;
        step += 1;
    }
    assert_eq!(used, bytes.len());
    bytes
}

fn aw_message_with(prefix: &str, detail: &str, suffix: &str) -> String {
    let parts = [prefix.as_bytes(), detail.as_bytes(), suffix.as_bytes()];
    String::from_utf8(aw_assemble(false, parts)).unwrap()
}
