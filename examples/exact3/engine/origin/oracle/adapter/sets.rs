    let offsets: Vec<_> = sites.iter().map(|s|s.argument.offset).collect();
    let sets: Vec<_> = sites.iter().map(|s|u8::from(s.operation==exact_plan::collection::Operation::Set)).collect();
    let mut table = vec![0;sites.len()*2+1];
    let mut first = vec![0;sites.len()];
    let reads=k::eo_set_places(&offsets,&sets,&mut table,&mut first).unwrap();
    assert_ne!(reads,u32::MAX);
    let mut places=BTreeMap::<usize,Vec<u32>>::new();
    for (at,slot) in first.into_iter().enumerate() {
        if slot==0 { continue; }
        let i=slot as usize-1;
        let value=if i==at { read(&sites[i]) } else { places.get(&i).cloned() };
        if let Some(v)=value { places.insert(at,v); }
    }
    places
