fn main(){
    let mut rng=Seed(6789);
    for j in 0..100000u64 {
        let x=match j%4 {0=>rng.next(),1=>rng.next()%0x200000000,2=>rng.next()%0x20000,_=>j};
        assert_eq!(base_to_u8(x).unwrap(),u8::try_from(x).map_or(-1,i64::from));
        assert_eq!(base_to_u16(x).unwrap(),u16::try_from(x).map_or(-1,i64::from));
        assert_eq!(base_to_u32(x).unwrap(),u32::try_from(x).map_or(-1,i64::from));
        assert_eq!(base_signed_u32(x as i64).unwrap(),u32::try_from(x as i64).map_or(-1,i64::from));
        assert_eq!(base_to_i32(x as i64).unwrap(),i32::try_from(x as i64).map_or(-2147483649,i64::from));
        let stride=(rng.next()%512) as u32;
        let prefix=rng.next() as u32;
        let expected=u32::try_from(x).ok().and_then(|n|n.checked_mul(stride)).and_then(|n|n.checked_add(prefix));
        assert_eq!(base_extent(x,stride,prefix).unwrap(),expected.map_or(-1,i64::from));
    }
    println!("100000 narrowing and checked extent trials");
}
