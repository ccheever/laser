fn snapshot_schema_bytes(plan: &Plan) -> Vec<u8> {
    let (words, bytes)=snapshot_transport::plan(plan);
    let ty=state_type(plan).0;
    let mut size=512usize;
    loop {
        let mut stack=vec![0;size];
        let mut rows=vec![0;size];
        let mut buf=vec![0;size];
        let mut order=vec![0;size];
        let mut tmp=vec![0;size];
        let mut dst=vec![0;size];
        let n=cli_k::cli_state_schema(&words,&bytes,ty,&mut stack,&mut rows,&mut buf,
                                         &mut order,&mut tmp,&mut dst).unwrap();
        if n==-1 {
            assert!(size<u32::MAX as usize);
            size=size.saturating_mul(2).min(u32::MAX as usize);
            continue;
        }
        dst.truncate(usize::try_from(n).unwrap());
        return dst;
    }
}

/// Materialize the canonical schema as a Rust Value for existing clients.
pub fn state_schema(plan:&Plan)->Value {
    serde_json::from_slice(&snapshot_schema_bytes(plan)).unwrap()
}

/// Hash the exact schema bytes, without reserializing the Value.
pub fn shape_digest(plan:&Plan)->String {
    let mut dst=[0;64];
    let schema=snapshot_schema_bytes(plan);
    assert_eq!(cli_k::cli_shape_digest(&schema,&mut dst).unwrap(),64);
    String::from_utf8(dst.to_vec()).unwrap()
}
