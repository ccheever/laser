// regions/loader.rs loader_from
if region_large(&[source,kernel,data,hints,source_row.unwrap_or_default()]) {
    return region_slots(source,kernel,data,hints,source_row,redirects);
}
let mut detail=[0];
write_k(|dst|regions_k::web_regions_loader_from(source.as_bytes(),kernel.as_bytes(),data.as_bytes(),
    hints.as_bytes(),source_row.unwrap_or_default().as_bytes(),source_row.is_some(),redirects,dst,&mut detail))
    .map_err(|err| match (err.as_str(),detail[0]) {
        ("K region error -3",n @ 1..=5) => write_k(|dst|regions_k::web_regions_loader_error(n,dst)).unwrap(),
        _=>err
    })
// regions/loader.rs loader_template
let flags=fallback as u32 | (aliases as u32)<<1 | (single as u32)<<2 | (redirects as u32)<<3 | (integrity as u32)<<4;
if template.len()>REGION_PAGE {return region_options(template,flags);}
write_k(|dst|regions_k::web_regions_alternatives(template.as_bytes(),flags,dst)).unwrap()
// regions/loader.rs continuation_declaration
if kernel.len()>REGION_PAGE {
    let mut writer=RegionWriter::default();
    writer.emit(11,0,0,kernel);
    return writer.text;
}
write_k(|dst|regions_k::web_regions_declaration(kernel.as_bytes(),dst)).unwrap()
// regions/loader.rs loader
let flags=fallback as u32 | (press.is_some_and(|r|r.aliases) as u32)<<1 |
    (press.is_some_and(|r|r.single) as u32)<<2 | (redirects as u32)<<3 | (integrity as u32)<<4 | (literal_build as u32)<<5;
let manifest=press.map_or(full_manifest,|r|r.manifest.as_str());
if region_large(&[kernel,manifest,hints,capture]) {
    return region_boot(kernel,manifest,hints,capture,press.is_some(),flags);
}
write_k(|dst|regions_k::web_regions_loader(kernel.as_bytes(),manifest.as_bytes(),hints.as_bytes(),capture.as_bytes(),press.is_some(),flags,dst,&mut [0]))
// regions/eligibility.rs share_url
regions_k::web_regions_share_url(shells.try_into().unwrap(),documents.try_into().unwrap(),routes.try_into().unwrap()).unwrap()
// regions/eligibility.rs supports_deferred_regions
region_flags(plan)&4!=0
// regions/eligibility.rs eligible
region_flags(plan)&1!=0
// regions/eligibility.rs uses_router_value
regions_k::web_regions_router(router_id(plan),&wire(ops)).unwrap()&4!=0
// regions/eligibility.rs router_operation
regions_k::web_regions_router(router_id(plan),&wire(std::slice::from_ref(op))).unwrap()&2!=0
// regions/eligibility.rs writes_router
regions_k::web_regions_router(router_id(plan),&wire(std::slice::from_ref(op))).unwrap()&1!=0
// regions/name_guards.rs direct_name_guard
let id=regions_k::web_regions_direct_code(router_id(plan),plan.code(code),&mut [0;2],&mut [0;6],&mut [0;18]).unwrap();
plan.strings.get(usize::try_from(id).ok()?)
// regions/name_guards.rs route_name_guard
let ops=region_walk(plan,vec![code]);
let result=regions_k::web_regions_name_guard(router_id(plan),&wire(&ops)).unwrap();
(result>=0).then_some(result==1)
// regions/name_guards.rs unmatched_name_guard
plan.facts.route_arms.as_ref().is_some_and(|arms|regions_k::web_regions_unmatched(
    arms.contains_key(&SPARSE_NAME_GUARDS),arms.contains_key(&id),regions_k::web_regions_guard_test(&name_guards(plan).tags,id,0).unwrap()).unwrap())
// region_cold.rs sri
super::write_k(|dst|regions_k::web_regions_sri(path.as_bytes(),dst)).unwrap()
// region_cold.rs verified
super::write_k(|dst|regions_k::web_regions_verified(path.as_bytes(),dst)).unwrap()
// region_cold.rs module
let (store,rows)=super::string_pairs(integrity);
let table=super::write_k(|dst|regions_k::web_regions_pairs(&store,&rows,false,dst)).unwrap().into_bytes();
super::write_k(|dst|regions_k::web_regions_module(url.as_bytes(),continuation.as_bytes(),&table,loader.unwrap_or_default().as_bytes(),loader.is_some(),dst)).unwrap()
// literal_regions.rs opening
let prelude=crate::routes::prelude(plan,true,false);
super::write_k(|dst|regions_k::web_regions_opening(prelude.as_bytes(),dst)).unwrap()
// literal_regions.rs continuation_view
super::write_k(|dst|regions_k::web_regions_view(factory.as_bytes(),dst)).unwrap()
// literal_regions.rs overlaps
generated.keys().any(|a|authored.keys().any(|b|regions_k::web_regions_overlap(a.as_bytes(),b.as_bytes()).unwrap()==1))
// regions.rs continuation
let mut store=vec![];
let mut rows=vec![];
for change in &document.edits {
    let source=store.len();
    store.extend_from_slice(change.source.as_bytes());
    let body=store.len();
    store.extend_from_slice(change.body.as_deref().unwrap_or_default().as_bytes());
    let flags=change.covering as usize | (change.route_url as usize)<<1 | (change.body.is_some() as usize)<<2;
    rows.extend([change.range.start,change.range.end,source,body-source,body,store.len()-body,flags].map(|v|u32::try_from(v).unwrap()));
}
let flags=handoff.literal_build as u32 | (handoff.redirects as u32)<<1 | (handoff.timers as u32)<<2 |
    (handoff.keep_covering as u32)<<3 | (document.rebind_controls as u32)<<4 | (document.early_controls as u32)<<5;
let cover=crate::output::covering_script_if(handoff.covering,handoff.tabpanel_covering);
let mut detail=[0];
let js=write_k(|dst|regions_k::web_regions_continuation(script.as_bytes(),&store,&rows,
    document.view.start.try_into().unwrap(),document.view.end.try_into().unwrap(),view.as_bytes(),
    live.as_bytes(),handoff.route_url.as_bytes(),handoff.paths.as_bytes(),cover.as_bytes(),flags,dst,&mut detail))
    .map_err(|e|match detail[0] {
        1=>"Continuation activation end".into(),2=>"Continuation activation opening".into(),
        3=>"Continuation view start".into(),4=>"Continuation view definition".into(),5=>"Continuation turn".into(),
        6=>"Continuation template needs one \"patch(r,prepared);routeCommit();\" point".into(),
        n if n>=7 && (n-7)<document.edits.len() as u32=>{
            let edit=&document.edits[(n-7)as usize];
            let point:String=edit.source.chars().take(64).collect();
            format!("Continuation edit {point:?} is outside its emitted part at {}",edit.range.start)
        }
        _=>e
    })?;
if local {local_delivery::check(&js)?;}
Ok(js)
// region_drafts.rs navigation_manifest
let mut rows=vec![];
let mut store=vec![];
for route in plan.routes.iter() {
    for s in [plan.str(route.name),plan.str(route.pattern)] {
        rows.extend([u32::try_from(store.len()).unwrap(),u32::try_from(s.len()).unwrap()]);
        store.extend_from_slice(s.as_bytes());
    }
    rows.push(route.notfound as u32);
}
super::write_k(|dst|regions_k::web_regions_rows(paths.as_bytes(),&store,&rows,dst)).unwrap()
// regions/eligibility.rs can_defer
if !crate::routes::input(plan) {return false;}
let ops=region_walk(plan,codes_for(plan,true,&stack_views(plan)));
regions_k::web_regions_can_defer(true,router_id(plan),&wire(&ops)).unwrap()
// regions.rs included
let (nodes,arms)=region_ancestry(plan,false);
regions_k::web_regions_included(&nodes,&arms,parent.map_or(0,|x|x.0+1),arm.map_or(0,|x|x.0+1)).unwrap()==1
// regions.rs handlers
let view=plan_view::view(plan);
let (nodes,arms)=region_links(plan,&view,false);
let inputs=plan.facts.route_inputs.iter().map(|&id|id as u32).collect::<Vec<_>>();
let mut events=vec![0;plan.handlers.len()];
let count=regions_k::web_regions_events(&view.nodes,&view.handlers,&inputs,&nodes,&arms,&mut events).unwrap();
events.truncate(count.try_into().unwrap());
let mut dst=vec![0;events.len()];
let n=regions_k::web_regions_handlers(&events,plan.facts.cold_region.is_some(),&mut dst).unwrap();
dst[..usize::try_from(n).unwrap()].iter().map(|&e|exact_plan::EventKind::from_wire(e).unwrap()).collect()
// regions.rs chunk
let path=write_k(|dst|regions_k::web_regions_chunk(source.as_bytes(),dst)).unwrap();
file_edit(files,&path,source.as_bytes(),0);
path
// regions/name_guards.rs template_selection
let cache=name_guards(plan);
arms.retain(|id,_|!regions_k::web_regions_guard_test(&cache.tags,*id,1).unwrap());
arms
// regions/name_guards.rs selection
let cache=name_guards(plan);
let name=route_name(runner).ok();
#[cfg(test)]
let name=name.filter(|_|!plan.facts.publication_work.scan_name_guards);
let mut ids=vec![0;cache.tags.len()+1];
let n=regions_k::web_regions_requests(&cache.tags,&cache.store,&cache.rows,name.is_some(),
    name.as_deref().unwrap_or_default().as_bytes(),&mut ids).unwrap();
let mut selected=BTreeMap::new();
for &id in &ids[..usize::try_from(n).unwrap()] {
    if id==SPARSE_NAME_GUARDS {selected.insert(id,0);continue;}
    #[cfg(test)] {
        let count=&plan.facts.publication_work.name_guard_evaluations;
        count.set(count.get()+1);
    }
    let subject=plan.regions[id as usize].subject;
    let tag=|v:Option<Value>| match v {Some(Value::Bool(b))=>b as u32,None=>2,_=>3};
    let view=runner.roots().first().and_then(|&v|runner.eval_at_view(v,subject).ok());
    let mut arm=regions_k::web_regions_complete_guard(1,tag(view)).unwrap();
    if arm==2 {arm=regions_k::web_regions_complete_guard(0,tag(runner.eval_root(subject).ok())).unwrap();}
    if arm>=0 {selected.insert(id,arm as usize);}
}
#[cfg(test)] {
    let count=&plan.facts.publication_work.name_guard_selections;
    count.set(count.get()+selected.len());
}
selected
// regions.rs has_multi_route_guards
route_guard_regions(plan).len()>=2
// regions.rs route_guard_regions
let cache=name_guards(plan);
let mut ids=vec![0;cache.tags.len()+1];
let n=regions_k::web_regions_guards(&cache.tags,&mut ids).unwrap();
ids.truncate(usize::try_from(n).unwrap());
ids
// regions/eligibility.rs data_eligible
#[cfg(test)]
if plan.facts.publication_work.exclude_data_regions {return supports_deferred_regions(plan)&&plan.router.is_some();}
if plan.router.is_none(){return false;}
let routes=plan.routes.iter().map(|r|r.render as u8 | (r.notfound as u8)<<7).collect::<Vec<_>>();
let slots=vec![0;plan.slots.len()];
regions_k::web_regions_read(router_id(plan),&slots,&routes,!plan.resources.is_empty(),!plan.mutations.is_empty(),
    false,crate::window_mode::enabled(plan),route_addressed(plan),crate::commands::requires_sync_activation(plan),
    crate::height_drag::releases(plan),crate::static_pages::has_static_pages(plan)).unwrap()&2!=0
// regions/eligibility.rs route_addressed
#[cfg(test)]
if plan.facts.publication_work.admit_local_reads {return !plan.resources.is_empty();}
let routes=plan.routes.iter().map(|r|r.render as u8).collect::<Vec<_>>();
let inputs=region_instructions(region_walk_words(plan,vec![],true,0,0));
regions_k::web_regions_addressed(router_id(plan),&routes,&wire(&inputs)).unwrap()
// regions/eligibility.rs guarded_frames
let frames=plan.nodes.iter().enumerate().filter_map(|(i,n)|crate::routes::entry_frame(plan,&n).then_some(i as u32)).collect::<Vec<_>>();
let (nodes,arms)=region_ancestry(plan,true);
regions_k::web_regions_frames(&nodes,&arms,&frames).unwrap()==1
// regions/eligibility.rs stack_views
let mut sites=vec![];
let mut subjects=vec![];
for (i,r) in plan.regions.iter().enumerate(){
    sites.extend([r.parent.map_or(0,|p|p.0+1),r.arm.map_or(0,|a|a.0+1)]);
    subjects.push(crate::route_scroll::entry_tabs(plan,exact_plan::RegionsId(i as u32)).map_or(0,|x|x.map_or(u32::MAX,|id|id.0+1)));
}
let (nodes,arms)=region_ancestry(plan,false);
let mut bits=vec![0;subjects.len()];
let n=regions_k::web_regions_views(&nodes,&arms,&sites,&subjects,&mut bits).unwrap();
assert_eq!(n,bits.len() as i64);
bits.iter().enumerate().filter_map(|(i,&v)|(v!=0).then_some(i)).collect()
// regions/eligibility.rs own_selection
#[cfg(test)]
if plan.facts.publication_work.restrict_kept_documents {return Some(selection(plan,runner));}
if !regions_k::web_regions_own(guarded_frames(plan),false,false).unwrap(){return None;}
let arms=selection(plan,runner);
let mut selected=plan.selection();
selected.facts.route_arms=Some(arms.clone());
let views=stack_views(&selected);
let timers=(0..plan.timers.iter().count()).collect::<Vec<_>>();
let needs=views.is_empty()&&needs_router(&selected,&timers,&views);
regions_k::web_regions_own(false,!views.is_empty(),needs).unwrap().then_some(arms)
// regions/eligibility.rs needs_router
let mut codes=node_codes(plan,true,stack_views);
codes.extend(timers.iter().flat_map(|&i|timer_codes(plan,&plan.timers[i])));
let stack=!stack_views.is_empty();
let url=stack && codes.iter().any(|&c|crate::url_inputs::reads(plan,c,false).is_some());
let ops=wire(&region_walk(plan,codes));
let mut spans=vec![];
let mut bodies=vec![];
for d in plan.derives.iter(){
    let candidate=d.owner.is_none() && !d.unsettled && crate::derive::validation_candidate(plan,d.body);
    let flags=d.owner.is_some() as u32 | (d.unsettled as u32)<<1 | (candidate as u32)<<2;
    let start=bodies.len();
    if candidate {bodies.extend(wire(&region_walk(plan,vec![d.body])));}
    spans.extend([flags,start.try_into().unwrap(),(bodies.len()-start).try_into().unwrap()]);
}
let needed=regions_k::web_regions_needs(router_id(plan),plan.slots.len() as u32,stack,url,&ops,&spans,&bodies).unwrap();
assert!(needed>=0);
needed==1
// scalar_region.rs visible
let mut handles=runner.roots().to_vec();
let mut pending=vec![0;handles.len()];
let mut n=regions_k::web_regions_visit(0,0,handles.len().try_into().unwrap(),false,&mut pending).unwrap();
let mut nodes=vec![];
loop {
    let request=regions_k::web_regions_visit_request(n.try_into().unwrap(),&pending).unwrap();
    if request== -1 {break;}
    let id=handles[usize::try_from(request).unwrap()];
    let inactive=runner.inactive(id);
    let start=handles.len();
    if !inactive {
        nodes.push(id);
        handles.extend(runner.view_node(id).unwrap().child_nodes().map(|c|c.id));
    }
    pending.resize(handles.len(),0);
    n=regions_k::web_regions_visit(n.try_into().unwrap(),start.try_into().unwrap(),
        (handles.len()-start).try_into().unwrap(),inactive,&mut pending).unwrap();
}
nodes
// regions.rs only_route_names
let mut ops=vec![];
let mut offsets=vec![0];
for code in std::iter::once(gate).chain(plan.derives.iter().map(|d|d.body)){
    let instructions=exact_plan::bytecode::instructions(plan.code(code)).map(Result::unwrap).collect::<Vec<_>>();
    ops.extend(wire(&instructions));
    offsets.push(ops.len().try_into().unwrap());
}
regions_k::web_regions_only_names(router.try_into().unwrap(),&offsets,&ops).unwrap()
