        let claim=provider_job(0,id.as_bytes(),&result.provider_rows);
        let module=std::str::from_utf8(&claim[1..]).unwrap();
        if claim[0]!=0 {return Err(module.to_owned());}
        let stem=&module[5..];
