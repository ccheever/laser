pub(crate) fn project_types(full:&Expanded,types:&contract_types::Types,selected:&Expanded)
    ->Result<Option<contract_types::Types>,()> {
    use cl_ffi::ffi as k;
    fn lifted(e:&Expanded)->bool {
        let names:Vec<_>=e.root.resources.iter().map(|r|u32::from(r.name.contains('#'))).collect();
        k::cl_components_lifted(&e.state_instances,&e.action_instances,&names,e.requests.len() as u32).unwrap()
    }
    if !lifted(full) && !lifted(selected){return Ok(None)}
    let mut names=BTreeMap::new();
    let mut spans=BTreeMap::new();
    let mut instances=|ex:&Expanded|{
        let mut rows=Vec::new();
        for site in &ex.instances {
            let a=names.len() as u32;
            let b=spans.len() as u32;
            rows.extend([site.parent.unwrap_or(u32::MAX),
                *names.entry(site.component.clone()).or_insert(a),
                *spans.entry(site.span).or_insert(b)]);
        }
        rows
    };
    let mut map=vec![0;selected.instances.len()];
    assert_eq!(k::cl_components_instances(&instances(full),&instances(selected),&mut map).unwrap(),0);
    type Row<'a>=(&'a str,Span,u32,u32);
    fn project<'a,T:PartialEq>(types:&[T],full:impl Iterator<Item=Row<'a>>,
        selected:impl Iterator<Item=Row<'a>>,map:&[u32],changed:&mut bool)->Result<Vec<usize>,()> {
        let mut names=BTreeMap::new();
        let mut spans=BTreeMap::new();
        let mut encode=|(name,span,inst,arity):Row<'a>,ty:u32|{
            let end=k::cl_components_base(name.as_bytes()).unwrap() as usize;
            let a=names.len() as u32;
            let b=spans.len() as u32;
            [*names.entry(&name[..end]).or_insert(a),*spans.entry(span).or_insert(b),inst,ty,arity]
        };
        let mut identities:Vec<&T>=vec![];
        let checked:Vec<_>=full.zip(types).flat_map(|(row,t)|{
            let key=identities.iter().position(|&other|other==t).unwrap_or_else(||{
                identities.push(t);identities.len()-1
            });
            encode(row,key as u32)
        }).collect();
        let chosen:Vec<_>=selected.flat_map(|r|encode(r,0)).collect();
        let mut indices=vec![0;chosen.len()/5];
        match k::cl_components_project(&checked,&chosen,map,&mut indices).unwrap(){
            0=>{},1=>return Err(()),3=>*changed=true,_=>panic!("bad projection")
        }
        Ok(indices.into_iter().map(|n|n as usize).collect())
    }
    fn states(ex:&Expanded)->impl Iterator<Item=Row<'_>>{
        ex.root.states.iter().zip(&ex.state_instances).map(|(s,&i)|(s.name.as_str(),s.span,i,u32::MAX))
    }
    fn actions(ex:&Expanded)->impl Iterator<Item=Row<'_>>{
        ex.root.actions.iter().zip(&ex.action_instances).map(|(a,&i)|(a.name.as_str(),a.span,i,a.params.len() as u32))
    }
    fn resources(ex:&Expanded)->impl Iterator<Item=Row<'_>>{
        ex.root.resources.iter().map(|r|(r.name.as_str(),r.span,ex.requests.get(&r.name).map_or(0,|p|p.1),u32::MAX))
    }
    fn mutations(ex:&Expanded)->impl Iterator<Item=Row<'_>>{
        ex.root.mutations.iter().map(|r|(r.name.as_str(),r.span,ex.requests.get(&r.name).map_or(0,|p|p.1),u32::MAX))
    }
    let root=&types.components[0];
    let mut changed=false;
    let slots=project(&root.slots,states(full),states(selected),&map,&mut changed)?;
    let acts=actions(full).zip(&root.actions).map(|((n,s,i,_),tys)|(n,s,i,tys.len() as u32));
    let actions=project(&root.actions,acts,actions(selected),&map,&mut changed)?;
    let resources=project(&root.resources,resources(full),resources(selected),&map,&mut changed)?;
    let mutations=project(&root.mutations,mutations(full),mutations(selected),&map,&mut changed)?;
    if !changed{return Ok(None)}
    let mut projected=types.clone();
    let dest=&mut projected.components[0];
    dest.slots=slots.into_iter().map(|i|root.slots[i].clone()).collect();
    dest.actions=actions.into_iter().map(|i|root.actions[i].clone()).collect();
    dest.resources=resources.into_iter().map(|i|root.resources[i].clone()).collect();
    dest.mutations=mutations.into_iter().map(|i|root.mutations[i].clone()).collect();
    Ok(Some(projected))
}
