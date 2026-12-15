        let mut input=Vec::with_capacity(slots.len()*3);
        for part in slots {
            let (tag,r)=match part {
                Slot::Held(r)=>(0,r),
                Slot::Fresh(r)=>(1,r),
                Slot::Created(_)=>unreachable!("unprojected child"),
            };
            input.extend([tag,r.start as u32,r.end as u32]);
        }
        let mut ranges=vec![0;input.len()];
        let mut index=vec![0;input.len()];
        let lengths=ce_bindings::ce_projection_splice(&input,&mut ranges,&mut index).unwrap();
        assert_ne!(lengths,u64::MAX);
        let parts=ranges[..lengths as u32 as usize].chunks_exact(3).map(|r|{
            let range=r[1] as usize..r[2] as usize;
            match r[0] {0=>Part::Held(range),1=>Part::Fresh(range),_=>unreachable!()}
        }).collect();
        let held=index[..(lengths>>32) as usize].chunks_exact(3)
            .map(|r|(r[0] as usize,r[1] as usize,r[2] as usize)).collect();
        Self{at,end,depth,parts,held}
