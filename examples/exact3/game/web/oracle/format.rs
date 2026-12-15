
include!(env!("WEB_FLOAT"));
fn check(bits:u64,single:bool) {
    let (debug,display)=if single {
        let v=f32::from_bits(bits as u32);
        (format!("{v:?}"),v.to_string())
    } else {
        let v=f64::from_bits(bits);
        (format!("{v:?}"),v.to_string())
    };
    let mut dst=[0;350];
    let d=ffi::gw_debug(bits,single,&mut dst).unwrap();
    assert_eq!(std::str::from_utf8(&dst[..d as usize]).unwrap(),debug,"{bits:x}");
    let d=ffi::base_display(bits,single,false,&mut dst).unwrap();
    assert_eq!(std::str::from_utf8(&dst[..d as usize]).unwrap(),display,"{bits:x}");
}
#[test]
fn k_bulk() {
    let mut n=0;
    let mut a=F32_BULK_SEED;
    let mut b=F64_BULK_SEED;
    for bits in named_f32_cases().into_iter().map(|(_,x)|x).chain(powers_of_two_f32())
        .chain((0..BULK_COUNT).map(|_|splitmix64(&mut a) as u32)){
        check(bits.into(),true);
        n+=1;
    }
    for bits in named_f64_cases().into_iter().map(|(_,x)|x).chain(powers_of_two_f64())
        .chain((0..BULK_COUNT).map(|_|splitmix64(&mut b))){
        check(bits,false);
        n+=1;
    }
    let mut h=[0;32];
    ffi::base_sha256(b"abc",&mut h).unwrap();
    let mut sha=Sha256::new();
    sha.update(b"abc");
    assert_eq!(sha.finish_hex(),h.iter().map(|x|format!("{x:02x}")).collect::<String>());
    println!("compared {n} Debug and Display pairs");
}
