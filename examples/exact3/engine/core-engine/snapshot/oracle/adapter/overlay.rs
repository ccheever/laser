        for (row,v) in authored_rows.chunks_exact_mut(3).zip(&eval.slots) {
            row[2]=pool.len() as u32;
            pool.push(v.clone());
        }
        assert_eq!(snapshot_abi::snapshot::ce_snapshot_committed_slots(
            &authored_rows,&live,0,&mut choices).unwrap(),0);
        eval.slots=choices.iter().map(|&n|pool[n as usize].clone()).collect();

