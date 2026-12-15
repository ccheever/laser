        let mut meta=Vec::new();
        for d in &plan.derives {
            meta.extend([d.owner.is_some() as u32,d.body.offset,d.body.len]);
        }
        let mut flags=vec![0u32;n];
        assert_eq!(snapshot_abi::code::ce_snapshot_constants(&meta,&plan.code,&mut flags).unwrap(),0);
        let is_const_derive:Vec<_>=flags.into_iter().map(|v|v!=0).collect();
