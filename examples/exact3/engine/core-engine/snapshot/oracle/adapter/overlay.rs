        for (i,row) in authored_rows.chunks_exact_mut(3).enumerate() {
            row[2]=pool.len() as u32;
            pool.push(eval.slot(i).unwrap().clone());
        }
        assert_eq!(snapshot_abi::snapshot::ce_snapshot_committed_slots(
            &authored_rows,&live,0,&mut choices).unwrap(),0);
        for (i,n) in choices.into_iter().enumerate() {eval.set_slot(i,pool[n as usize].clone())?;}

