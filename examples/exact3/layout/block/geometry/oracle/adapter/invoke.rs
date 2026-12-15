pub fn call<V:Wire>(args:&[u32])->V {
    let mut answer=[0;12];
    let bytes=input(args).map(u32::to_le_bytes);
    assert!(lb_native::lb_geo_call(bytes.as_flattened(),&mut answer).unwrap());
    V::decode(answer)
}
