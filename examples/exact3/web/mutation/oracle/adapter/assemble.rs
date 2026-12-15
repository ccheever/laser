    let (begin,end)=edit_tables.map_or((u32::MAX,u32::MAX),
        |t|(u32::try_from(t.start).unwrap(),u32::try_from(t.end).unwrap()));
    let capacity=activation.len()+view.len()+js.len()+160;
    let mut alternate=vec![0;if begin==u32::MAX {0}else{capacity}];
    let mut spans=[0;6];
    let mut activation=k::write(capacity,|dst|k::web_mutation_assemble(
        activation.as_bytes(),view.as_bytes(),js.as_bytes(),plan.facts.tx_split as u8,
        census.split_regions as u8,begin,end,
        tail_remove.map_or(u32::MAX,|p|p.try_into().unwrap()),adopt.try_into().unwrap(),
        &mut spans,&mut alternate,dst))?;
    if spans[0]!=u32::MAX {page.activation_view=Some(spans[0] as usize..spans[1] as usize);}
    page.edit_activation=(spans[2]!=u32::MAX).then(||{
        alternate.truncate(spans[2] as usize);
        String::from_utf8(alternate).unwrap()
    });
    if spans[3]!=u32::MAX {page.region_edits.push(Edit::at(spans[3] as usize,remove,Some(String::new())));}
    if spans[4]!=u32::MAX {page.region_edits.push(Edit::at(spans[4] as usize,&js[adopt..spans[5] as usize],None));}
