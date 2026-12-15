mod k {
    include!(concat!(env!("S"), "/abi/gd.rs"));
}
use exact_game_data as r;
fn numbers() -> Vec<u64> {
    let mut v = vec![0, 1, u64::MAX, u64::MAX - 1, 0x9e3779b97f4a7c15];
    for i in 0..20 {
        let p = 10u64.pow(i);
        v.extend([p - 1, p, p + 1]);
    }
    v.extend((0..64).map(|i| 1 << i));
    v.extend((0..4096u64).map(|i| i.wrapping_mul(0x2545f4914f6cdd1d)));
    v
}
mod hash;
mod text;
#[test]
fn padded() {
    for n in numbers() {
        let mut buf = [99; 17];
        assert_eq!(k::gd_hex16(&mut buf, n), Ok(16));
        assert_eq!(&buf[..16], r::hex16(n).as_bytes());
        assert_eq!(buf[16], 99);
        assert_eq!(k::gd_hex16(&mut buf[..15], !n), Ok(0));
        assert_eq!(&buf[..16], r::hex16(n).as_bytes());
    }
    println!("hex16 {} matched", numbers().len());
}
mod codec;
mod fixed;
mod index;
mod generated;
