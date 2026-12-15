include!("abi/replay.rs");
fn main() {
    let data = std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    let mut buf = data.as_slice();
    let mut n = 0;
    while !buf.is_empty() {
        let mut read = || {
            let (v, rest) = buf.split_at(4);
            buf = rest;
            usize::try_from(u32::from_le_bytes(v.try_into().unwrap())).unwrap()
        };
        let (len, bytes, size) = (read(), read(), read());
        let name = std::str::from_utf8(&buf[..len]).unwrap();
        let mut state = vec![0; size];
        let code = ew_replay(&buf[len..len + bytes], &mut state).unwrap();
        assert_eq!(
            code,
            0,
            "{name} step {} field {} state {:?}",
            code / 100,
            code % 100,
            &state[..32]
        );
        n += 1;
        buf = &buf[len + bytes..];
    }
    assert!(n > 0);
    println!("{n} native worker traces matched");
}
