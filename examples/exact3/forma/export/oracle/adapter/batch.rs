fn judged_on(base:&str,folding:Folding,members:&[&[Op]],vocab:&Vocab)->Judged{
    use laser_forma as k;
    let mut at=Judged{text:base.to_owned(),folding,refused:vec![]};
    let mut slots=vec![None;members.len()];
    let mut head=[0;67];
    let mut order=vec![0;members.len()];
    let mut flags=vec![0;members.len()];
    let mut reply=0;
    let mut ids=vec![];
    loop{
        let n=crate::budget::import_loan(|state|k::forma_export_judge(reply,at.text.len() as u64,&ids,state,&mut head,&mut order,&mut flags).unwrap());
        if n==0{break}
        let active=&order[head[0] as usize..head[1] as usize];
        let ops:Vec<_>=active.iter().flat_map(|&i|members[i as usize].iter().cloned()).collect();
        ids.clear();
        let all=match stepped_all(&at.text,&ops,vocab){
            Err(all)=>all,
            Ok(text)=>match crate::check(&text,vocab){
                Ok(folding)=>{at.text=text;at.folding=folding;reply=1;continue}
                Err(all)=>{
                    if let Ok(design)=crate::parse(&text){
                        let tape=crate::check_wire::design(&design,&Vocab::default());
                        let mut keys=vec![];
                        for &i in active{
                            for op in members[i as usize]{
                                if let Op::SetToken{name,..}|Op::SetDial{name,..}=op{
                                    keys.extend((i+1).to_le_bytes());
                                    keys.extend((u32::try_from(name.len()).unwrap()).to_le_bytes());
                                    keys.extend(name.as_bytes());
                                }
                            }
                        }
                        let lines=all.iter().map(|d|d.line).collect::<Vec<_>>();
                        ids.resize(lines.len(),0);
                        let n=k::forma_export_blame(&tape,&keys,&lines,&mut vec![0;6*ops.len()+3],&mut ids).unwrap();
                        assert_ne!(n,u32::MAX);
                        ids.truncate(n as usize);
                    }
                    all
                }
            }
        };
        reply=2;
        let mut to=vec![0;all.len()];
        assert!(k::forma_export_recipients(active,&ids,&mut to).unwrap());
        for (recipient,d) in to.into_iter().zip(all){
            if recipient!=0{slots[recipient as usize-1].get_or_insert_with(Vec::new).push(d)}
        }
    }
    at.refused=slots.into_iter().enumerate().filter_map(|(i,v)|v.map(|d|(i,d))).collect();
    at
}
