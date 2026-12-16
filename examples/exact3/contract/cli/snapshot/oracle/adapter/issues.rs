    let (raw,ids)=snapshot_issue_rows(&errors);
    let mut order=vec![0;errors.len()];
    let n=cli_k::cli_snapshot_issues(&raw,&ids,&mut order).unwrap();
    let mut slots:Vec<_>=errors.into_iter().map(Some).collect();
    let errors:Vec<_>=order[..usize::try_from(n).unwrap()].iter()
        .map(|&i|slots[i as usize].take().unwrap()).collect();
