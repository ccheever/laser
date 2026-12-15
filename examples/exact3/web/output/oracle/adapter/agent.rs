    let projected=contract::agent_manifest::agent_manifest(compiled)
        .map(|m|contract::agent_manifest::web_bytes(&contract::agent_manifest::public_web_manifest(&m)));
    let failed=projected.is_err();
    let payload=projected.unwrap_or_else(String::into_bytes);
    let (names,ends)=output::pack(files.keys().chain(assets.keys()).map(String::as_str));
    let mut meta=[0;2];
    let mut packet=output::bytes(|dst|web_output_k::web_output_agent_packet(
        &names,&ends,failed,&payload,&mut meta,dst));
    let data=packet.split_off(meta[1] as usize);
    #[cfg(test)]
    if !failed {
        let key=output::bytes(|dst|web_output_k::web_output_agent_attach(&names,&ends,dst));
        assert_eq!(key,packet);
    }
    let key=String::from_utf8(packet).unwrap();
    match meta[0] {
        0=>{files.insert(key,data);Ok(())},
        1|2=>Err(refusal(INPUT,key,String::from_utf8(data).unwrap()).into()),
        _=>unreachable!(),
    }
}
