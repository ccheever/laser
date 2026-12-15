fn ranked<P>(indexed:Vec<(usize,SweepOutcome<P>)>)->Vec<SweepOutcome<P>>{
    let errors=indexed.iter().map(|(_,item)|item.error.to_bits()).collect::<Vec<_>>();
    let indices=indexed.iter().map(|(i,_)|u32::try_from(*i).unwrap()).collect::<Vec<_>>();
    let mut keys=vec![0;indexed.len()];
    let mut order=vec![0;indexed.len()];
    assert!(scenario_k::sc_rank(&errors,&indices,&mut keys,&mut order).unwrap());
    let mut slots=indexed.into_iter().map(|(_,r)|Some(r)).collect::<Vec<_>>();
    order.into_iter().map(|i|slots[i as usize].take().unwrap()).collect()
}
