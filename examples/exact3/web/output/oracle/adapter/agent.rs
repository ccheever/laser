    let projected=contract::agent_manifest::agent_manifest(compiled)
        .map(|m|contract::agent_manifest::web_bytes(&contract::agent_manifest::public_web_manifest(&m)));
    let failed=projected.is_err();
    let payload=projected.unwrap_or_else(String::into_bytes);
    let flat=web_output_k::file_map::flat(files);
    let (paths,limits)=output::pack(assets.keys().map(String::as_str));
    let mut meta=[0;2];
    let mut wire=output::with_space(flat.len()+payload.len()+256,|dst|
        web_output_k::web_output_agent_map(&flat,&paths,&limits,failed,&payload,&mut meta,dst));
    #[cfg(test)]
    {
        let (names,ends)=output::pack(files.keys().chain(assets.keys()).map(String::as_str));
        let mut expected=[0;2];
        let packet=output::bytes(|dst|web_output_k::web_output_agent_packet(
            &names,&ends,failed,&payload,&mut expected,dst));
        assert_eq!(meta,expected);
        if !failed {
            let key=output::bytes(|dst|web_output_k::web_output_agent_attach(&names,&ends,dst));
            assert_eq!(key,packet[..expected[1] as usize]);
        }
        if meta[0]!=0 {assert_eq!(wire,packet);}
    }
    match meta[0] {
        0=>{*files=web_output_k::file_map::unflat(&wire);Ok(())},
        1|2=>{
            let repair=wire.split_off(meta[1] as usize);
            Err(refusal(INPUT,String::from_utf8(wire).unwrap(),String::from_utf8(repair).unwrap()).into())
        },
        _=>unreachable!(),
    }
}
