mod k {
    include!(env!("GM_ABI"));
}
fn main() {
    let mut d = vec![0; 65536];
    let mut block = vec![b'x'; 65536];
    block[0] = b'#';
    let mut state = 0;
    let mut total = 0u64;
    while total <= u32::MAX as u64 {
        let p = k::gm_page(&block, state, false, &mut d).unwrap();
        assert_eq!(p.written, 0);
        assert_eq!(p.consumed, 65536);
        state = p.state;
        total += p.consumed as u64;
    }
    let p = k::gm_page(b"x\nlaunch 1 cold - - 1", state, true, &mut d).unwrap();
    let kept = &d[..p.written as usize];
    assert_eq!(kept, b"launch 1 cold - - 1");
    let mut v = [0; 102];
    assert_eq!(k::gm_readings(kept, &mut v).unwrap(), 0);
    assert_eq!(v[46], 1.0f64.to_bits());
    println!(
        "{} input bytes, {} retained, {} launch",
        total + p.consumed as u64,
        p.written,
        v[45]
    );
}
