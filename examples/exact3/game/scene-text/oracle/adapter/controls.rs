        let mut pool=Vec::new();
        let mut ends=Vec::new();
        for field in [&m.name,&desc.type_name(m.node),&m.unit,&variants,effective.unwrap_or(""),raw.unwrap_or(""),&shape(desc,m.node),&children,&hints(desc,m.node)]{
            pool.extend_from_slice(field.as_bytes());
            ends.push(u32::try_from(pool.len()).unwrap());
        }
        let mut dst=vec![0;160+6*pool.len()];
        let n=st_k::st_control(&pool,&ends,effective.is_some(),raw.is_some(),source,&mut dst).unwrap();
        dst.truncate(n.try_into().unwrap());
        out.push(String::from_utf8(dst).unwrap());
