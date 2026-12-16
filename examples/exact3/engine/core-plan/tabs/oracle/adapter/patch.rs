    let mut names=BTreeMap::new();
    let mut intern=|s:&String|{
        let next=names.len() as u32;
        *names.entry(s.clone()).or_insert(next)
    };
    let old:Vec<_>=tab.facts.keys().map(&mut intern).collect();
    let new:Vec<_>=fresh.keys().map(&mut intern).collect();
    let ordered:Vec<_>=order.iter().map(&mut intern).collect();
    let mut flags=vec![0;old.len()+new.len()];
    let action=abi::cp_tabs_patch(&old,&new,&ordered,&mut flags).unwrap();
    let retired_facts:Vec<_>=tab.facts.keys().zip(&flags)
        .filter_map(|(key,&remove)|(remove!=0).then(||key.clone())).collect();
    let mut retain=flags[old.len()..].iter();
    fresh.retain(|_,_|*retain.next().unwrap()!=0);
    let replacement_facts=match action{
        0=>None,
        1=>{
            let mut next=tab.facts.clone();
            for address in &retired_facts {next.remove(address);}
            next.append(&mut fresh);
            Some(next)
        }
        _=>panic!("invalid patch loan"),
    };
