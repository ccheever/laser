mod k {
    include!(env!("PLAN_BINDINGS"));
}
fn word(b: &[u8]) -> usize {
    u32::from_le_bytes(b[..4].try_into().unwrap()) as usize
}
fn main() {
    let binary = std::fs::read(std::env::current_exe().unwrap()).unwrap();
    let mut empty = [0; 1];
    assert_eq!(k::plan_texts_call(20, &binary, &mut empty), Ok(1));
    assert_eq!(empty, [1]);
    assert_eq!(k::plan_texts_max_string(), Ok(1 << 26));
    let data = std::fs::read("vectors.bin").unwrap();
    let mut v = data.as_slice();
    let mut n = 0;
    let mut fail = 0;
    while !v.is_empty() {
        let op = v[0];
        let size = word(&v[1..]);
        let input = &v[5..5 + size];
        let len = word(&v[5 + size..]);
        let expected = &v[9 + size..9 + size + len];
        v = &v[9 + size + len..];
        let mut buf = vec![99; len + 1];
        let got = k::plan_texts_call(op.into(), input, &mut buf);
        if got != Ok(len as u32) || buf[..len] != *expected || buf[len] != 99 {
            println!(
                "{} op{} input {:?} got {:?} {:?}, expected {:?}",
                n,
                op,
                String::from_utf8_lossy(input),
                got,
                buf,
                expected
            );
            fail += 1;
        }
        n += 1;
    }
    assert_eq!(fail, 0);
    println!("native matched {n}");
}
