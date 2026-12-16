    let mut out=vec![];
    for (group,text) in [format!("{scene:?}"),format!("{layout:?}"),format!("{demand:?}")].iter().enumerate() {
        let mut rows=vec![k::CCCount::default();text.len()];
        let mut names=vec![0;8*text.len()];
        let mut triples=vec![0;text.len()*3];
        let n=k::cc_counts(group as u32,text.as_bytes(),&mut triples,&mut rows,&mut names).unwrap();
        assert_ne!(n,u32::MAX);
        for row in &rows[..n as usize] {
            let name=&names[row.start as usize..row.end as usize];
            out.push((std::str::from_utf8(name).unwrap().to_owned(),row.value));
        }
    }
