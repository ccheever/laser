            let rows=tuples.iter().map(|(m,pair)|json!([m,changed(&pair[0]),want(&pair[0]).map(|(v,_)|v),want(&pair[1]).map(|(v,_)|v)])).collect::<Vec<_>>();
            let queue=token_ops.iter().filter_map(|op|match op{Op::SetToken{when,..}=>Some(when),_=>None}).collect::<Vec<_>>();
            let input=refs::tape(&json!([under,decl.whens.iter().map(|w|&w.conds).collect::<Vec<_>>(),queue,rows]));
            let i=mode_id(tuples.iter().map(|(m,_)|m),modes).unwrap();
            let mut axes=vec![0;modes.len()];
            let mut picks=vec![0;modes.len()];
            let mut selected=vec![0;modes.len()];
            let n=crate::budget::import_loan(|state|laser_forma::forma_export_narrow(&input,u32::try_from(i).unwrap(),&mut axes,&mut picks,&mut selected,state).unwrap());
            let found=(n!=0).then(||selected[..n as usize].iter().map(|&k|modes[k as usize].clone()).collect::<Modes>());
