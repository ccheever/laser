fn strings<'a>(values:impl IntoIterator<Item=&'a str>)->(String,Vec<u32>) {
    let mut s=String::new();
    let mut ends=vec![0];
    for v in values {s.push_str(v);ends.push(s.len().try_into().unwrap());}
    (s,ends)
}
fn gate_tag(value:Option<Value>)->u32 {
    match value { Some(Value::Bool(b))=>1+b as u32,_=>0 }
}
fn parameter_kind(kind:TypeKind)->u32 {
    match kind {
        TypeKind::String=>0,TypeKind::Number=>1,TypeKind::Bool=>2,
        TypeKind::Record=>3,TypeKind::Option=>4,_=>5
    }
}
pub(crate) fn initial_read(plan:&Plan, runner:&DevStyleSnapshot,set:&LaunchSet)->bool {
    let Ok(Value::Record(entry))=regions::top(runner) else {return false};
    let Some(name)=entry.get(1).and_then(Value::as_str) else {return false};
    let flags=(!plan.resources.is_empty()) as u32 | (super::stateful(plan) as u32)<<1 | 4;
    let route=plan.routes.iter().position(|r|!r.notfound&&plan.str(r.name)==name);
    let own=route.map(|r|own_params(plan.route_table(),r));
    let encode=|g:&Term|gate_tag(decide(g,own.as_deref(),name).1);
    let gates=set.refused.iter().map(|(_,_,g)|g.as_ref().map_or(0,encode))
        .chain(set.rows.iter().map(|r|encode(&r.gate))).collect::<Vec<_>>();
    k::web_routing_initial(flags,&gates).unwrap()==1
}

pub(crate) fn document(plan:&Plan,runner:&DevStyleSnapshot,set:&LaunchSet,keep_headers:bool)->Result<Launch,String> {
    let ordinary=cfg!(debug_assertions)&&std::env::var_os("EXACT_ROUTE_REQUESTS_TEST_ORDINARY").is_some_and(|mode|mode=="1");
    let flags=(!plan.resources.is_empty()) as u32 | (super::stateful(plan) as u32)<<1
        | (super::enabled(plan) as u32)<<2 | (sources::platforms(plan) as u32)<<3 | (ordinary as u32)<<4;
    if flags!=7 {return Ok(Launch::default())}
    let Value::Record(entry)=regions::top(runner)? else {return Err("The early request needs a route entry".into())};
    let name=entry.get(1).and_then(Value::as_str).ok_or("The early request needs a route name")?;
    let (routes,ends)=strings(plan.routes.iter().map(|r|plan.str(r.name)));
    let policy=plan.routes.iter().map(|r|if r.notfound {3} else {match r.render {
        RenderPolicy::Request=>1,RenderPolicy::Client=>2,_=>0
    }}).collect::<Vec<_>>();
    let found=k::web_routing_entry(flags,name.as_bytes(),routes.as_bytes(),&ends,&policy).unwrap();
    if found==0 {return Ok(Launch::default())}
    let route=usize::try_from(found-1).unwrap();
    let own=own_params(plan.route_table(),route);
    let mut guarded=false;
    let mut allowed=vec![];
    for g in plan.route_guards.iter().filter(|g|g.route.0 as usize==route) {
        guarded=true;
        allowed.extend(plan.route_guard_resources(g));
    }
    if guarded && allowed.is_empty(){return Ok(Launch::default())}
    let pages=plan.resource_pages.iter().map(|p|p.resource.0).collect::<Vec<_>>();
    let (resources,re)=strings(plan.resources.iter().map(|r|plan.str(r.name)));
    let (fetches,fe)=strings(plan.fetches.iter().map(|f|plan.str(plan.sources[f.source.0 as usize].name)));
    let draft=Plan::new(plan);
    let mut rows=Vec::new();
    let mut fragments=Vec::<String>::new();
    for row in &set.rows {
        let (gate,value)=decide(&row.gate,Some(&own),name);
        let tag=gate_tag(value);
        let n=k::web_routing_resource(tag,row.resource.as_bytes(),resources.as_bytes(),&re,&pages,&allowed,guarded as u8).unwrap();
        if n==0 {continue}
        let index=u32::try_from(n-1).map_err(|_|"A launch row names a resource")?;
        let source=u32::try_from(k::web_routing_source(row.source.as_bytes(),fetches.as_bytes(),&fe).unwrap())
            .map_err(|_|"A launch row names a declared source")?;
        let fetch=&plan.fetches[source as usize];
        let headers=plan.fetch_parts(fetch.headers).map(|(_,v)|v).collect::<String>();
        let kinds=plan.sources[fetch.source.0 as usize].params.iter()
            .map(|p|plan.type_(plan.source_params[p.0 as usize].ty).kind).collect::<Vec<_>>();
        let types=kinds.iter().map(|x|parameter_kind(*x)).collect::<Vec<_>>();
        if k::web_routing_supported(plan.str(fetch.body).as_bytes(),headers.as_bytes(),&types).unwrap()!=1 {
            return Ok(Launch::default())
        }
        let fresh=k::web_routing_fresh(&rows,source).unwrap()==1;
        let mask=plan.resources[index as usize].placeholder.is_none() as u32 |
            (sources::carried(plan,fetch) as u32)<<1 |
            (row.args.iter().any(|(_,a)|!matches!(a,Term::Literal(_))) as u32)<<2;
        rows.extend([index,source,mask,row.args.len() as u32]);
        fragments.push(row.origin.clone());
        fragments.push(if tag==0 {js(&gate)} else {String::new()});
        fragments.push(if fresh {mutation::request(&draft,fetch)?} else {String::new()});
        for (i,(_,arg)) in row.args.iter().enumerate() {
            fragments.push(js_for_kind(arg,kinds.get(i).copied().unwrap_or(TypeKind::String)));
        }
    }
    if k::web_routing_early(&rows).unwrap()==0 {return Ok(Launch::default())}
    let helpers=draft.facts.expr_helpers.get().definitions(false,false)?;
    let url=super::url_prelude(plan);
    let (text,ends)=strings([name,&url,&helpers,sources::REQUEST_HELPERS].into_iter()
        .chain(fragments.iter().map(String::as_str)));
    let flags=plan.facts.development as u32 | (keep_headers as u32)<<1 | (super::prelude_encodes(plan) as u32)<<2;
    let mut meta=vec![0;3+set.rows.len()];
    let mut html=k::write("document",text.len()+4096,|dst|k::web_routing_document(flags,text.as_bytes(),&ends,&rows,&mut meta,dst))
        .map_err(|_|"invalid launch draft")?;
    let preconnect=html.split_off(meta[0] as usize);
    assert_eq!(preconnect.len(),meta[1] as usize);
    let sources=meta[3..][..meta[2] as usize].iter().map(|s|*s as usize).collect();
    Ok(Launch{html,preconnect,sources})
}
