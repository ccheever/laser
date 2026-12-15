fn main() {
    for x in [0u64,1,255,65536,0xfffffffe,0xffffffff,1<<32,(1<<32)+1,1<<63,u64::MAX] {
        let n=usize::try_from(x).unwrap();
        assert_eq!(base_usize_u32(x).unwrap(),u32::try_from(n).map_or(-1,i64::from));
        assert_eq!(base_fits_usize(x).unwrap(),usize::try_from(x).is_ok());
    }
    println!("10 native usize edges");
}
