#[path = "abi/crypto.rs"]
mod k;
use exact_data_crypto as reference;
fn main() {
    let mut seed = 0x18478291346u64;
    for _ in 0..1000 {
        let bytes = std::array::from_fn(|_| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            (seed >> 56) as u8
        });
        let mut dst = [42; 37];
        assert_eq!(k::crypto_format_uuid(&bytes, &mut dst[..35]).unwrap(), 0);
        assert_eq!(dst, [42; 37]);
        assert_eq!(k::crypto_format_uuid(&bytes, &mut dst).unwrap(), 36);
        assert_eq!(&dst[..36], reference::format_uuid(bytes).as_bytes());
        assert_eq!(dst[36], 42);
    }
    println!("1000 UUID comparisons and short-buffer retries passed");
}
