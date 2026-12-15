        if !(SELECT & exact_core_plan::PAINT_ORDER!=0 && self.stacking) {return Some(Vec::new());}
        let updated=self.keeps_stacking(core,last,&change.updated);
        let removed=change.removed.iter().map(|id|{
            let effect=last.stacking_inputs.as_ref().and_then(|m|m.get(id)).is_some_and(|v|v.has_effect());
            let held=numbers.held(*id).is_some_and(|n|last.tables.sides.stacking.contains_key(&u64::from(n)));
            effect as u8 | ((held as u8)<<1)
        }).collect::<Vec<_>>();
        let select=ce_bindings::ce_projection_structure_keeps;
        if select(updated,&removed,&[],&mut []).unwrap()==u32::MAX {return None;}
        let reader=core.reader();
        let mut rows=Vec::new();
        let mut facts=Vec::new();
        for &id in &change.created {
            let row=reader.get(id)?;
            let (kind,site)=self.site(core,id)?;
            let inputs=Self::stacking_inputs(core,&row,kind,site);
            facts.push(inputs.has_effect() as u8 | ((crate::stacking::can_change(&self.plan,site) as u8)<<1));
            rows.push((id,inputs));
        }
        let mut keep=vec![0;rows.len()];
        let n=select(true,&[],&facts,&mut keep).unwrap();
        (n!=u32::MAX).then(||keep[..n as usize].iter().map(|&i|rows[i as usize]).collect())
