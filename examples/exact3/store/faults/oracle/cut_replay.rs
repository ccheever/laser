include!(concat!(env!("S"), "/cut/cut.rs"));
fn num(b: &mut &[u8]) -> u32 {
    let n = u32::from_le_bytes(b[..4].try_into().unwrap());
    *b = &b[4..];
    n
}
fn field<'a>(b: &mut &'a [u8]) -> &'a [u8] {
    let n = num(b) as usize;
    let (part, left) = b.split_at(n);
    *b = left;
    part
}
fn main() {
    let data = std::fs::read(concat!(env!("S"), "/cuts.bin")).unwrap();
    let mut b = data.as_slice();
    let mut count = 0;
    while !b.is_empty() {
        let root = field(&mut b);
        let input = field(&mut b);
        let want = field(&mut b);
        let counters = [num(&mut b) + 2, num(&mut b) + 3];
        let mut got = [2, 3];
        let mut dst = vec![0; want.len() + 1];
        let n = sf_cut(root, input, &mut got, &mut dst).unwrap();
        println!(
            "case {count} {n}/{} counters {:?}/{:?}",
            want.len(),
            got,
            counters
        );
        assert_eq!(n as usize, want.len());
        assert_eq!(got, counters);
        assert_eq!(dst.pop(), Some(0));
        assert!(
            dst == want,
            "first difference {:?}",
            dst.iter().zip(want).position(|(a, b)| a != b)
        );
        count += 1;
    }
    println!("{count} native cut traces matched");
}
