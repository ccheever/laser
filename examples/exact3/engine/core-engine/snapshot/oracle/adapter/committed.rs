        let names=snapshot_symbols(authored.slots.iter().map(|s|authored.str(s.name))
            .chain(self.plan.slots.iter().map(|s|self.plan.str(s.name))));
        let mut authored_rows:Vec<u32>=authored.slots.iter().zip(&names)
            .flat_map(|(s,&name)|[name,u32::from(s.owner.is_some()),0]).collect();
        let mut live=vec![];
        let mut pool=vec![Value::Unit];
        let mut choices=vec![0;authored.slots.len()];
        for (i,s) in self.plan.slots.iter().enumerate() {
            if let Some(v)=session.slot(SlotsId(i as u32)) {
                live.extend([names[authored.slots.len()+i],u32::from(s.owner.is_some()),pool.len() as u32]);
                pool.push(v.clone());
            }
        }
        // The first evaluation sees only roots. Preserve live scoped
        // values for the overlay after sequential local initializers.
        let roots:Vec<u32>=live.chunks_exact(3).filter(|row|row[1]==0).flatten().copied().collect();
        assert_eq!(snapshot_abi::snapshot::ce_snapshot_committed_slots(
            &authored_rows,&roots,0,&mut choices).unwrap(),0);
        let slots:Vec<Value>=choices.iter().map(|&n|pool[n as usize].clone()).collect();

