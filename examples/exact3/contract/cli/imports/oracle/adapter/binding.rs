pub(crate) fn standalone_members(file: &File) -> Result<(), CompileError> {
    let line=file.components.iter().flat_map(|c|&c.members.lines).next();
    let block=file.members.as_ref();
    let path=line.map(|l|l.path.as_str()).unwrap_or_default();
    let name=block.map(|b|b.name.as_str()).unwrap_or_default();
    let mut code=[u32::MAX];
    let mut message=vec![0;path.len()+name.len()+160];
    let n=cli_k::binding::cli_standalone_members(line.is_some(),block.is_some(),
        path.as_bytes(),name.as_bytes(),&mut code,&mut message).unwrap();
    message.truncate(n.try_into().unwrap());
    let (id,span)=match code[0] {
        0=>return Ok(()),
        1=>("contract-use-unresolved",line.unwrap().span),
        2=>("contract-members-unlisted",block.unwrap().span),
        _=>unreachable!(),
    };
    Err(name_error(id,String::from_utf8(message).unwrap(),span))
}

fn splice(host:&mut contract_syntax::Component,at:contract_syntax::members::Splice,
          block:contract_syntax::Component) {
    fn pack(c:&contract_syntax::Component)->(Vec<u32>,Vec<u32>){
        let mut ids=vec![];
        let mut ends=vec![];
        for n in [c.states.len(),c.persist.len(),c.derives.len(),c.resources.len(),
                  c.mutations.len(),c.actions.len(),c.tasks.len(),c.sequences.len()] {
            ids.extend(0..u32::try_from(n).unwrap());
            ends.push(ids.len().try_into().unwrap());
        }
        (ids,ends)
    }
    let (h,he)=pack(host);
    let (mut b,be)=pack(&block);
    for id in &mut b { *id+=u32::try_from(h.len()).unwrap(); }
    let cuts=[at.states,at.persist,at.derives,at.resources,at.mutations,at.actions,at.tasks,at.sequences]
        .map(|n|u32::try_from(n).unwrap());
    let mut ids=vec![0;h.len()+b.len()];
    let mut ends=[0;8];
    assert!(cli_k::binding::cs_splice(&h,&he,&cuts,&b,&be,&mut ids,&mut ends).unwrap());
    fn publish<T>(host:&mut Vec<T>, block:Vec<T>, offset:usize, ids:&[u32]){
        let mut previous:Vec<_>=host.drain(..).map(Some).collect();
        let mut inserted:Vec<_>=block.into_iter().map(Some).collect();
        for &raw in ids {
            let i=raw as usize;
            let item=if i<offset {previous[i].take()} else {inserted[i-offset].take()};
            host.push(item.unwrap());
        }
    }
    let mut lo=0;
    let mut range=|i:usize| {
        let hi=ends[i] as usize;
        let result=&ids[lo..hi];
        lo=hi;
        result
    };
    publish(&mut host.states,block.states,h.len(),range(0));
    publish(&mut host.persist,block.persist,h.len(),range(1));
    publish(&mut host.derives,block.derives,h.len(),range(2));
    publish(&mut host.resources,block.resources,h.len(),range(3));
    publish(&mut host.mutations,block.mutations,h.len(),range(4));
    publish(&mut host.actions,block.actions,h.len(),range(5));
    publish(&mut host.tasks,block.tasks,h.len(),range(6));
    publish(&mut host.sequences,block.sequences,h.len(),range(7));
}
