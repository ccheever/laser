// regions/loader.rs loader_from
let mut detail=[0];
write_k(|dst|regions_k::web_regions_loader_from(source.as_bytes(),kernel.as_bytes(),data.as_bytes(),
    hints.as_bytes(),source_row.unwrap_or_default().as_bytes(),source_row.is_some(),redirects,dst,&mut detail))
    .map_err(|err| match detail[0] {
        n @ 1..=5 => write_k(|dst|regions_k::web_regions_loader_error(n,dst)).unwrap(),
        _=>err
    })
// regions/loader.rs loader_template
let flags=fallback as u32 | (aliases as u32)<<1 | (single as u32)<<2 | (redirects as u32)<<3 | (integrity as u32)<<4;
write_k(|dst|regions_k::web_regions_alternatives(template.as_bytes(),flags,dst)).unwrap()
// regions/loader.rs continuation_declaration
write_k(|dst|regions_k::web_regions_declaration(kernel.as_bytes(),dst)).unwrap()
// regions/loader.rs loader
let flags=fallback as u32 | (press.is_some_and(|r|r.aliases) as u32)<<1 |
    (press.is_some_and(|r|r.single) as u32)<<2 | (redirects as u32)<<3 | (integrity as u32)<<4 | (literal_build as u32)<<5;
let manifest=press.map_or(full_manifest,|r|r.manifest.as_str());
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
let ops=exact_plan::bytecode::instructions(plan.code(code)).collect::<Result<Vec<_>,_>>().ok()?;
let id=regions_k::web_regions_direct(router_id(plan),&wire(&ops)).unwrap();
plan.strings.get(usize::try_from(id).ok()?)
// regions/name_guards.rs route_name_guard
let ops=active::walk(plan,vec![code]);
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
let ops=active::walk(plan,codes_for(plan,true,&stack_views(plan)));
regions_k::web_regions_can_defer(true,router_id(plan),&wire(&ops)).unwrap()
// regions.rs handlers
let events=plan.nodes.iter().filter(|n|included(plan,n.parent,n.arm)).flat_map(|n|n.handlers.iter())
    .map(|h|plan.handler(h).event as u8).collect::<Vec<_>>();
let mut dst=vec![0;events.len()];
let n=regions_k::web_regions_handlers(&events,plan.facts.cold_region.is_some(),&mut dst).unwrap();
dst[..usize::try_from(n).unwrap()].iter().map(|&e|exact_plan::EventKind::from_wire(e).unwrap()).collect()
// regions.rs chunk
let path=write_k(|dst|regions_k::web_regions_chunk(source.as_bytes(),dst)).unwrap();
files.insert(path.clone(),source.as_bytes().to_vec());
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
