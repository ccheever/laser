#[test]
fn cd_generated_clock() {
    const SPECIAL:[u64;10]=[0,1<<63,1,(1<<63)+1,0x7ff0000000000000,0xfff0000000000000,
                              0x7ff8000000000000,0xfff8000000000000,0x7ff0000000000001,u64::MAX];
    let mut seed=0x504f4c4cu64;
    let mut finite=0;
    for i in 0..1_000_000 {
        let mut bits=[0;3];
        for (j,v) in bits.iter_mut().enumerate() {
            seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            *v=if i<1000{SPECIAL[i/[1,10,100][j]%10]}else{seed};
        }
        let [start,period,cutoff]=bits;
        let expected=beat_after(f64::from_bits(start),f64::from_bits(period),f64::from_bits(cutoff));
        let actual=crate::k::cd_beat_after(start,period,cutoff).unwrap();
        if expected.is_nan() {assert!(f64::from_bits(actual).is_nan(),"{bits:?}");}
        else {assert_eq!(actual,expected.to_bits(),"{bits:?}");}
        finite+=usize::from(expected.is_finite());
    }
    println!("GENERATED clock 1000000 {finite}");
}
