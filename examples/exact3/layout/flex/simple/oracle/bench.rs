pub fn bench_inline(axis: usize) {
    use std::hint::black_box;
    let mut hash=0u64;
    for k in [4,12,16,22,30,34,40,46] {
        let value=inline_case(black_box(k+axis),256);
        assert_ne!(value,0);
        hash=hash.wrapping_mul(37).wrapping_add(value);
    }
    black_box(hash);
    if std::env::args().nth(1).as_deref()==Some("check") {
        let mut all=0u64;
        for k in 0..360{
            all=all.wrapping_mul(41).wrapping_add(inline_case(k,1));
        }
        println!("{hash} {all}");
    }
}
