        // One ordinal per admitted entry, including synthetic and non-role slots.
        let overrides:Vec<_>=entries.iter().map(|e| e.role.as_deref().unwrap_or("")).collect();
        cx.roles.extend(super::design_packet::role_rows(2,&overrides).into_iter()
            .map(|(i,name)|(name,entries[i].span)));
        let mut text=Vec::new();
        for e in &entries {
            text.push((e.name.as_str(),0));
            text.push((e.role.as_deref().unwrap_or(""),0));
            text.push((e.value.as_str(),0));
            text.extend(e.slices.iter().map(|s|(s.as_str(),0)));
        }
        let (ids,first)=super::design_packet::keys(text.iter().copied());
        let string=|id:u32|text[first[id as usize]].0.to_owned();
        let mut data=Vec::new();
        let mut tuples=Vec::new();
        let mut pos=0;
        for e in &entries {
            let end=pos+3+e.slices.len();
            tuples.extend_from_slice(&ids[pos+3..end]);
            data.extend([ids[pos],if e.role.is_some(){ids[pos+1]}else{u32::MAX},ids[pos+2],
                e.kind as u32,u32::from(e.inherited),u32::try_from(tuples.len()).unwrap()]);
            pos=end;
        }
        let mut output=vec![0;entries.len()*3];
        let mut distinct=vec![0;entries.len()+tuples.len()];
        let n=crate::ffi::cl_theme_entry_index(0,&data,&tuples,&mut output,&mut distinct,&mut vec![0;tuples.len()+1]).unwrap();
        assert_ne!(n,u32::MAX);
        cx.motion.clear();
        cx.measures.clear();
        let mut start=0;
        for (e,row) in entries.iter().zip(output.chunks_exact(3)){
            let end=row[2] as usize;
            match row[0]{
                0=>{},
                1=>cx.measures.push((e.name.clone(),e.kind,distinct[start..end].iter().map(|&id|string(id)).collect())),
                2=>cx.motion.push((e.name.clone(),string(row[1]))),
                _=>unreachable!(),
            }
            start=end;
        }
        assert_eq!(start,n as usize);
        crate::scale::declare(cx, folding.tokens.iter().map(|t| t.name.clone()).collect());
