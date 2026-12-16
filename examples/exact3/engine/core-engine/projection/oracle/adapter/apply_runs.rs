        let runs=self.splices.iter().zip(&taken).flat_map(|(s,items)|[s.at as u32,s.end as u32,items.len() as u32]).collect::<Vec<_>>();
        let mut regions=vec![0;self.splices.len()*4];
        let mut visits=vec![0;regions.len()];
        let lengths=ce_bindings::ce_projection_apply(&runs,tables.items.len() as u32,&mut regions,&mut visits).unwrap();
        assert_ne!(lengths,u64::MAX);
        let mut moved=0u64;
        let mut start=0;
        let mut transfers=Vec::new();
        for group in regions[..lengths as u32 as usize].chunks_exact(4) {
            let mut cursor=group[0] as usize;
            let mut values=Vec::with_capacity(group[2] as usize);
            for i in start..=group[3] as usize {
                let splice=&self.splices[i];
                values.extend(tables.items[cursor..splice.at].iter_mut().map(core::mem::take));
                values.append(&mut taken[i]);
                cursor=splice.end;
            }
            start=group[3] as usize+1;
            values.extend(tables.items[cursor..group[1] as usize].iter_mut().map(core::mem::take));
            assert_eq!(values.len(),group[2] as usize);
            moved+=values.len() as u64;
            transfers.push((group[0] as usize..group[1] as usize,values));
        }
        for (range,rows) in transfers.into_iter().rev(){ tables.items.splice(range,rows); }
        let visits=visits[..(lengths>>32) as usize].chunks_exact(2)
            .map(|v|v[0] as usize..v[1] as usize).collect::<Vec<_>>();
