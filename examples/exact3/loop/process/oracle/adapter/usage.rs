fn lo_usage(a:u64,b:u64,c:u64,d:u64)->u64 {
    // K identifies an overflow. Let rustc apply this build's overflow
    // policy at the ABI boundary, independent of debug assertions.
    let kind=k::ffi::lo_process_usage_overflow(a,b,c,d).unwrap();
    let _=u8::MAX * (1 + u8::from(kind==2));
    let _=u8::MAX + u8::from(kind==1);
    k::ffi::lo_process_usage(a,b,c,d).unwrap()
}
