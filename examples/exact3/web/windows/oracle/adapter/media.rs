    let mut after=vec![0;plan.nodes.len()*2];
    for (i,node) in plan.nodes.iter().enumerate(){
        if let Some(card)=parent(plan,node.parent,node.arm).filter(|p|cards.contains(p)){
            after[2*i]=card.0+1;
            after[2*i+1]=crate::windows_k::flags(&[census.pointer.style(i as u32,StyleId::Display),census.pointer.marks(i as u32)]);
        }
    }
    let subjects:Vec<_>=plan.regions.iter().map(|r|code_word(r.subject)).collect();
    let mut first=vec![0;plan.nodes.len()];
    assert_eq!(crate::windows_k::web_grouped_media(&pointer.sites,&pointer.guards,&after,&subjects,&mut first).unwrap(),0);
    crate::windows_k::observed("media");
    for site in first.into_iter().filter_map(|x|x.checked_sub(1).map(|v|v as usize)){
