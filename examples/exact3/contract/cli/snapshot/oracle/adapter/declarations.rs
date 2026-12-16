fn snapshot_typescript(plan:&Plan, kind:&str, digest:&str)->Vec<u8> {
    let (words,text)=snapshot_transport::plan(plan);
    let mut size=512usize;
    loop {
        let mut dst=vec![0;size];
        let mut stack=vec![0;size];
        let n=cli_k::cli_activity_declarations(&words,&text,state_type(plan).0,
                    kind.as_bytes(),digest.as_bytes(),&mut stack,&mut dst).unwrap();
        if n == -1 {
            assert!(size<u32::MAX as usize);
            size=size.saturating_mul(2).min(u32::MAX as usize);
            continue;
        }
        assert!(n>0,"missing activity declarations");
        dst.truncate(n as usize);
        return dst;
    }
}
