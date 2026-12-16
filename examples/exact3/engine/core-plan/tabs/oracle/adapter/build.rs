    let v=projection::input(nodes,holes);
    let mut slots=vec![0;v.nodes.len()];
    let mut tops=vec![0;nodes.len()];
    let mut sizes=[0;2];
    assert_eq!(abi::cp_tabs_facts(&v.nodes,&tabbed.panels,&tabbed.windows,&v.spans,&v.text,
        &mut slots,&mut tops,&mut sizes).unwrap(),0);
    tops.truncate(sizes[1] as usize);
    let facts=slots[..6*sizes[0] as usize].chunks_exact(6).map(|r|{
        let k=r[0] as usize;
        let entry=&v.entries[k];
        let site=||v.keys[k].to_owned();
        Fact{
            up:r[1].checked_sub(1),
            direct:r[2]!=0,
            strings:entry.strings.clone(),
            selected:entry.selected,
            site:(r[3]!=0).then(site),
            contents:if r[5]!=0 {Some(site())} else {r[4].checked_sub(1).map(|i|holes[i as usize].clone())},
            window:r[5]!=0,
        }
    }).collect();
    Facts{nodes:facts,tops,waiting}
