mod digest {
    include!(env!("LO_DIGEST_ABI"));
}
fn lo_digest(data:&[u8])->String {
    if bypass("digest"){return String::new()}
    let mut buffer=[0;32];
    assert_eq!(digest::ffi::base_sha256(data,&mut buffer).unwrap(),32);
    written(|dst|ffi::lo_defects_hex(&buffer,dst).unwrap())
}
