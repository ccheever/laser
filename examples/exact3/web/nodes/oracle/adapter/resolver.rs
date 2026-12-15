// The expression owner supplies finite alternatives or the unselected
// text proof. The K reader owns membership, ordering and visibility.
fn k_resolve(plan:&Plan,from:Option<usize>,name:&str,constant:bool)->Result<usize,String> {
    use crate::webnodes_k::ffi;
    let count=plan.nodes.len();
    let parent=|node:Option<NodesId>,arm:Option<exact_plan::ArmsId>|
        [node.map_or(0,|id|id.0+1),arm.map_or(0,|id|id.0+1)];
    let nodes=plan.nodes.iter().flat_map(|r|parent(r.parent,r.arm)).collect::<Vec<_>>();
    let regions=plan.regions.iter().flat_map(|r|parent(r.parent,r.arm)).collect::<Vec<_>>();
    let arms=plan.arms.iter().map(|a|a.region.0).collect::<Vec<_>>();
    let loops=plan.regions.iter().map(|r|u32::from(r.kind==RegionKind::Each)).collect::<Vec<_>>();
    let navigation=(0..count).map(|i|u32::from(literal(plan,i,PropId::NavigationKey).is_some())).collect::<Vec<_>>();
    let origins=vec![0;count]; // the map owner supplies copy diagnostics below
    let mut sites=vec![0;6*count];
    let mut paths=vec![0;count.max(1)];
    loop {
        let n=ffi::web_nodes_sites_build(&nodes,&regions,&arms,&loops,&navigation,&origins,&mut sites,&mut paths).unwrap();
        if n==-1 {paths.resize(paths.len().checked_mul(2).unwrap(),0);continue}
        paths.truncate(n.try_into().unwrap());
        break;
    }
    let mut store=String::new();
    let mut facts=vec![];
    let mut add=|i:usize,kind:u32,a:&str,b:&str|{
        let offset=store.len();
        store.push_str(a);
        store.push_str(b);
        let word=|n:usize|u32::try_from(n).unwrap();
        facts.extend([word(i),kind,word(offset),word(a.len()),word(offset+a.len()),word(b.len())]);
    };
    let proof=plan.unselected();
    for &i in &declarations(plan).sites {
        let b=id_binding(plan,i).unwrap();
        if constant {
            match crate::expr::id_text(&proof,b.expr,&id_scope(&proof,i)) {
                Some(IdText::Constant(s))=>add(i,0,&s,""),
                Some(IdText::Edges{prefix,suffix})=>add(i,1,&prefix,&suffix),
                None=>add(i,4,"",""),
            }
        } else if let Some(s)=literal(plan,i,PropId::Id) {
            add(i,0,&s,"");
        } else if let Some((prefix,suffix))=keyed_template(plan,i) {
            add(i,2,&prefix,&suffix);
        } else {
            let mut alternatives=Vec::new();
            if crate::expr::finite(plan,b.expr,&id_scope(plan,i),&mut |v|{
                alternatives.push(v.text().to_owned());
                Ok(quote(v.text()))
            }).is_ok(){
                for s in alternatives {add(i,3,&s,"")}
            }
        }
    }
    let mut rows=vec![0;facts.len()];
    let n=ffi::web_nodes_declarations(count.try_into().unwrap(),&facts,store.as_bytes(),&mut rows).unwrap();
    rows.truncate(n.try_into().unwrap());
    let source=from.map_or(0,|i|u32::try_from(i+1).unwrap());
    let read=|s:&[u32],d:&[u32]|ffi::web_idref_read(name.as_bytes(),source,if constant{2}else{0},s,&paths,d,store.as_bytes()).unwrap();
    crate::nodes_adapter::detail("resolve");
    let answer=read(&sites,&rows);
    let show_sites=|visible:bool|{
        let mut copy=sites.clone();
        if !visible {
            for row in copy.chunks_exact_mut(6){row[0]=0;row[3]=0;}
        }
        let mut ids=rows.chunks_exact(6).filter(|row|read(&copy,row)>>32==0)
            .map(|row|row[0] as usize).collect::<Vec<_>>();
        ids.dedup();
        ids
    };
    match answer>>32 {
        0=>Ok(answer as u32 as usize),
        5 if constant=>Err(format!("id reference {name:?} has no constant target; declare a target with that constant id")),
        5=>Err(format!("id reference {name:?} from site {from:?} matches target sites {:?}; give exactly one target in the same row or one unconditional target",show_sites(false))),
        6=>Err(conditional_target(name)),
        7|8=>Err(duplicate(plan,name,&show_sites(true))),
        9=>Err(format!("id reference {name:?} non-constant id could take the same value; use a constant id or distinct literal prefix or suffix")),
        _=>unreachable!(),
    }
}
fn existing_target(plan:&Plan,from:Option<usize>,name:&str)->Result<usize,String>{
    k_resolve(plan,from,name,false)
}
fn unique_constant(plan:&Plan,name:&str)->Result<usize,String>{
    k_resolve(plan,None,name,true)
}
