        let (keys,values):(Vec<_>,Vec<_>)=cx.contract_overlays.iter().unzip();
        let (ids,_)=super::members::key_rows(true,keys.iter().map(|p|p.as_os_str().as_encoded_bytes())
            .chain([key.as_os_str().as_encoded_bytes(),path.as_os_str().as_encoded_bytes()]));
        let canonical=values.get(ids[keys.len()] as usize);
        let written=values.get(ids[keys.len()+1] as usize);
        let op=cli_k::cli_read_entry_source(canonical.is_some(),written.is_some(),cx.policy.is_some()).unwrap();
        let text=match op {
            1=>Ok(canonical.unwrap().to_string()),
            2=>Ok(written.unwrap().to_string()),
