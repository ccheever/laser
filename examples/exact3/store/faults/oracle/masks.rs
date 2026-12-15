include!(concat!(env!("S"), "/masks/masks.rs"));
fn main() {
    for n in (0u64..=40).chain([63, 64, 255, 256]) {
        let mut dst = [u32::MAX;104];
        let count = sf_masks(n, &mut dst).unwrap() as usize;
        let expected = exact_store_faults::masks(n as usize);
        assert_eq!(&dst[..count], expected);
        assert_eq!(dst[count], u32::MAX);
        if count != 0 {
            dst.fill(0);
            assert_eq!(sf_masks(n, &mut dst[..count-1]), Ok(u32::MAX));
            assert_eq!(dst, [0;104]);
        }
    }
    println!("45 mask families matched");
}
