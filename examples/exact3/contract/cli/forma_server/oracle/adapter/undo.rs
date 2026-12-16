        let fields=snap.iter().flat_map(|(f,_,d)|[f.as_str(),d.as_str()])
            .chain(issued.after.iter().flat_map(|(f,d)|[f.as_str(),d.as_str()])).collect::<Vec<_>>();
        let packed=crate::forma::packet(snap.len(),0,&fields);
        let mut rows=vec![0;issued.after.len()];
        let count=crate::fs_ffi::cli_fs_stale(&packed,0,true,&mut rows).unwrap();
        let stale=rows[..usize::try_from(count).unwrap()].iter().map(|i|fields[*i as usize]).collect::<Vec<_>>();
