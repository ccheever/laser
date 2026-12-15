mod k {
    include!(env!("PLAN_BINDINGS"));
}
fn word(b: &[u8]) -> usize {
    u32::from_le_bytes(b[..4].try_into().unwrap()) as usize
}
mod wasm {
    include!(env!("PLAN_WASM"));
}
fn scalar() {
    let bytes = std::fs::read("scalar.bin").unwrap();
    assert_eq!(bytes.len() % 48, 0);
    for row in bytes.chunks_exact(48) {
        let mut words = row
            .chunks_exact(8)
            .map(|b| u64::from_le_bytes(b.try_into().unwrap()));
        let [id, a, b, c, d, expected] = std::array::from_fn(|_| words.next().unwrap());
        let (native, interpreted) = match id {
            0 => (
                k::plan_texts_request(a, b, c, d),
                wasm::REQUEST.run([a, b, c, d]),
            ),
            1 => (k::plan_texts_advance(a, b, c), wasm::ADVANCE.run([a, b, c])),
            2 => (k::plan_texts_category_span(a), wasm::CATEGORY_SPAN.run([a])),
            _ => unreachable!(),
        };
        assert_eq!(native.unwrap(), expected);
        assert_eq!(interpreted, expected);
    }
}
fn main() {
    scalar();
    let mut checked = 0;
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        assert_eq!(
            k::plan_texts_space(c as u32).unwrap(),
            c.is_whitespace(),
            "{c:?}"
        );
        checked += 1;
    }
    println!("whitespace matched {checked}");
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
        if got != Ok(u32::try_from(len).unwrap()) || buf[..len] != *expected || buf[len] != 99 {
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
