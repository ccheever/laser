        candidates.push((route,module));
        placed.push((file.clone(),index,range.clone()));
    }
    let (data,spans)=super::split_pairs(candidates.iter().map(|(n,s)|(*n,s.as_str())));
    let mut order=vec![0;candidates.len()];
    let count=split_k::web_split_group(&data,&spans,&mut order).unwrap();
    let mut modules=order[..usize::try_from(count).unwrap()].iter().map(|&i|candidates[i as usize].clone()).collect::<BTreeMap<_,_>>();
