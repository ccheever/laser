mod region_work {
    use std::collections::BTreeSet;
    include!("region_reference.rs");

    pub fn cases() {
        for mask in 0u64..256 {
            let yes=|i:u32| mask>>i&1!=0;
            let select=(exact_core_plan::WINDOWS*yes(0) as u32)
                | (exact_core_plan::PAGINATED*yes(1) as u32);
            let request=gate(select,yes(2),yes(3),yes(4),yes(5),yes(6),yes(7));
            let input=[u64::from(select),yes(2) as u64,yes(3) as u64,yes(4) as u64,yes(5) as u64,yes(6) as u64,yes(7) as u64];
            super::record("region_prepare",110,"",&[],&input,0,&[request.into()]);
            if mask<16 {
                let mode=render(yes(0),yes(1),yes(2),yes(3));
                let input=[yes(0) as u64,yes(1) as u64,yes(2) as u64,yes(3) as u64];
                super::record("region_render",111,"",&[],&input,0,&[mode.into()]);
            }
        }
        for base in [&[][..],&[0],&[4,11],&[1,2,7,8,17,18,19],&[u64::MAX]] {
            for reads in [&[][..],&[0],&[1,2,3],&[4,7,15,16,19],&[u64::MAX]] {
                for clock in [None,Some(0),Some(4),Some(10),Some(18),Some(u64::MAX)] {
                    let mut changed:BTreeSet<_>=base.iter().copied().collect();
                    if let Some(tick)=clock {changed.insert(tick);}
                    let hit=changed.iter().any(|id| reads.contains(id));
                    let mut expected=vec![changed.len() as u64,hit as u64];
                    expected.extend(changed);
                    let args=[base,reads].concat();
                    super::record("region_changed",109,"",&args,&[base.len() as u64,clock.is_some() as u64,clock.unwrap_or(0)],0,&expected);
                }
            }
        }
    }
}
