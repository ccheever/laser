        let changed=ops.iter().map(|x|x.0.as_str()).chain(contract_ops.iter().map(|x|x.0.as_str())).collect::<Vec<_>>();
        let mut fields=snap.iter().flat_map(|(f,_,d)|[f.as_str(),d.as_str()]).collect::<Vec<_>>();
        fields.extend(changed.iter().copied());
        fields.extend(seen.iter().chain(requires.iter()).flat_map(|(f,d)|[f.as_str(),d.as_str()]));
        let packed=crate::forma::packet(snap.len(),changed.len(),&fields);
        let mut rows=vec![0;snap.len()+requires.len()];
        let count=crate::fs_ffi::cli_fs_stale(&packed,seen.len().try_into().unwrap(),write,&mut rows).unwrap();
        let stale=rows[..usize::try_from(count).unwrap()].iter().map(|i|fields[*i as usize]).collect::<Vec<_>>();
