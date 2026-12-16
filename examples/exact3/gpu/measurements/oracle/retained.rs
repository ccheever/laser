// Both original and adapted Evidence receive the same accepted rows.
// Only one 64 KiB input buffer is needed to cross the old aggregate limit.
#[path = "adapt/admission.rs"]
mod adapt;
#[path = "stock/admission.rs"]
mod stock;
mod k {
    include!(env!("GM_ABI"));
}
fn main() {
    let mut a = stock::frame_bar::Evidence::default();
    let mut b = adapt::frame_bar::Evidence::default();
    let mut line = String::from("# block\t1\theavy\tfree\tvulkan\t1\t");
    line.push_str(&"x".repeat(65536 - line.len()));
    let prior = "held\t2\tsteady\tnot read: before";
    assert!(a.row(prior) && b.row(prior));
    let mut seen = 0u64;
    while seen <= u64::from(u32::MAX) {
        assert!(a.row(&line) && b.row(&line));
        seen += line.len() as u64;
    }
    for row in [
        "held\t1\theavy\tnot read: after",
        "# complete\t3",
        "# complete\t3",
    ] {
        assert!(a.row(row) && b.row(row));
    }
    for i in 0..6 {
        assert_eq!(
            format!("{:?}", a.work(i / 2, i % 2)),
            format!("{:?}", b.work(i / 2, i % 2))
        );
    }
    // Send a single decimal in consecutive windows. The Rust oracle
    // parses the same value with a shorter, redundant prefix of zeros.
    let first = b"launch 1 cold - - ";
    assert_eq!(k::gm_route(first).unwrap(), 2);
    let mut out = vec![0; 65536];
    let mut digits = Vec::new();
    let mut state = 0;
    let mut bytes = 0u64;
    let pad = vec![b'0'; 65536];
    for part in std::iter::once(first.as_slice())
        .chain(std::iter::repeat_n(pad.as_slice(), 65537))
        .chain(std::iter::once(b"1.0000001".as_slice()))
    {
        let r = k::gm_decimal_page(part, state, &mut out).unwrap();
        assert_eq!(r.consumed as usize, part.len());
        bytes += u64::from(r.consumed);
        digits.extend_from_slice(&out[..r.written as usize]);
        assert!(digits.len() <= 64);
        state = r.state;
    }
    let mut v = [0; 102];
    assert_eq!(k::gm_time_row(&digits, &mut v).unwrap(), 0);
    let expected = stock::launches("launch 1 cold - - 0001.0000001")[0][0].unwrap();
    assert_eq!(v[46], expected.submission.to_bits());
    println!("{seen} {bytes} {}", digits.len());
}
