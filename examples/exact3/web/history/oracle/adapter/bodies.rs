// Each section replaces the entire named body in the scratch copy.
// @route_moves stores_live
let mut input=Input::new(&[router as u32,(router>>32) as u32,allow_shrinking as u32]);
input.code(plan,code);
(input.bytes(ffi::web_stores_live,"stores_live")==[1]).then_some(())
// @route_instances code_replace
// The part-wise scanner seeks the needle's first byte. An empty needle
// stays on the whole-buffer path, so it answers up to u32::MAX bytes.
if source.len()+from.len()+to.len()>1<<23 && !from.is_empty() {
    return Input::replace_parts(source,from,to,true,1<<23);
}
let mut input=Input::default();
for x in [source,from,to] {input.text(x);}
input.string(ffi::web_route_instances,"code_replace")
// @web_keep eligible_indices
Input::keep(plan,census).bytes(ffi::web_keep_indices,"keep_indices").into_iter()
    .enumerate().filter_map(|(i,b)|(b!=0).then_some(i)).collect()
// @web_keep plan_digest12
Input{m:vec![],data:plan.encode()}.string(ffi::web_keep_digest,"keep_digest")
// @web_keep runtime
Input{m:indices.iter().map(|&i|i as u32).collect(),data:plan_digest12(plan).into_bytes()}
    .string(ffi::web_web_keep_emit,"web_keep_emit")
// @web_keep wire_runtime
let mut args=Input::new(&[0,routed as u32,(!plan.resource_pages.is_empty()) as u32]);
args.m.extend(indices.iter().map(|&i|i as u32));
args.data=if indices.is_empty(){vec![0;12]}else{plan_digest12(plan).into_bytes()};
args.data.extend(runtime.as_bytes());
let result=args.string(ffi::web_keep_wire,"keep_wire");
args.data.truncate(12);
args.m[0]=1;
args.data.extend(head.as_bytes());
*head=args.string(ffi::web_keep_wire,"keep_wire");
result
// @web_persist wrap_init
let mut args=Input::new(&[reached_i as u32]);
args.m.extend(persisted.iter().map(|(i,_)|*i as u32));
args.data=init.into_bytes();
args.string(ffi::web_persist_init,"persist_init")
// @web_persist wire_commit
Input{m:vec![has_persisted as u32],data:runtime.into_bytes()}.string(ffi::web_persist_commit,"persist_commit")
// @tab_keys emit
let args=Input{m:vec![authored as u32,root.is_some() as u32],data:root.unwrap_or_default().as_bytes().to_vec()};
html.extend(args.bytes(ffi::web_tab_emit,"tab_emit"));
// @tab_keys idempotent_inline_install
Input::new(&[authored as u32]).string(ffi::web_tab_install,"tab_install")
// @route_window app_id_hash
Input::routes(plan,app_id).string(ffi::web_window_hash,"window_hash")
// @route_window has_link_window
let mut args=Input::new(&[0,0]);
args.targets(plan);
args.bytes(ffi::web_window_enabled,"window_link")[0]!=0
// @route_window enabled
let mut args=Input::new(&[plan.router.is_some() as u32,crate::commands::selected(plan).open_window as u32]);
args.targets(plan);
args.bytes(ffi::web_window_enabled,"window_enabled")[1]!=0
// @route_window runtime
Input::window(plan,app_id,webpage_origin).string(ffi::web_window_emit,"window_emit")
// @route_scroll scroll_selector
Input::selector(plan,kinds,literal).string(ffi::web_scroll_selector,"scroll_selector")
// @route_split runtime_for
let flags=history_policy(plan,false).bytes(ffi::web_split_policy,"split_policy");
Input::split(plan,development,controls,embed,app_id,&flags).string(ffi::web_route_split_emit,"route_split_emit")
// @route_kept instances
let mut args=Input::new(&[dev as u32,delayed as u32,startup as u32,slots.ordinary as u32,plan.facts.binding_graph.get() as u32]);
let reached=crate::resource::slots(plan);
for (pos,slot) in slots.kept.iter().enumerate(){
    args.m.push(slot.index as u32);
    let ty=plan.slot(SlotsId(reached[slot.index])).ty;
    let check=if crate::list_maximum::contains(plan,ty){crate::list_maximum::admit(plan,ty,format!("row[{pos}]"),"kept value")}else{String::new()};
    args.text(&check);
}
args.string(ffi::web_route_kept_emit,"route_kept_emit")
// @web_persist eligible_slots
Input::persisted(plan,census,reached).bytes(ffi::web_persist_slots,"persist_slots")[1..]
    .iter().enumerate().filter_map(|(i,&ok)|(ok!=0).then_some((i,reached[i]))).collect()
// @web_persist has_persisted_slots
Input::persisted(plan,&crate::census::Census::default(),&[]).bytes(ffi::web_persist_slots,"persist_has")[0]!=0
// @web_persist runtime
let mut bytes=Input::persist(plan,persisted,settings).bytes(ffi::web_persist_emit,"persist_emit");
let tag=bytes.remove(0);
let text=String::from_utf8(bytes).unwrap();
if tag==0 {Ok(text)}else{Err(text)}
// @route_scroll scroll_session
let input=history_scroll_input(plan,kinds,retained,task,carry,private,(keep_rows,document_window));
Ok(input.string(ffi::web_route_scroll_emit,"route_scroll_emit"))
// @route_fragments fragment_link
Input::fragments(plan,code).bytes(ffi::web_fragment_link,"fragment_link")[0]!=0
// @tab_keys select
let mut input=Input::guards(plan);
let requests=input.bytes(ffi::web_tab_guards,"tab_requests");
if requests[0]==0{return Selection::default()}
let mut guarded=Plan::new(plan);
let mut arms=plan.facts.route_arms.clone().unwrap_or_default();
for (id,region) in plan.regions.iter().enumerate() {
    if requests[id+1]!=1{continue}
    let scope=props::site_scope(&guarded,region.parent,region.arm);
    input.m[4+2*plan.bindings.len()+id*3]=match expr::constant(&guarded,region.subject,&scope) {
        Some(Value::Bool(true))=>2,Some(Value::Bool(false))=>3,_=>1
    };
}
for (id,&tag) in input.bytes(ffi::web_tab_guards,"tab_guards")[1..].iter().enumerate(){
    if tag>=2 {arms.insert(id as u32,(tag-2) as usize);}
}
guarded.facts.route_arms=(!arms.is_empty()).then_some(arms);
let flags=Input::tab(plan,&guarded).bytes(ffi::web_tab_select,"tab_select");
Selection{enabled:flags[0]!=0,authored:flags.iter().skip(1).enumerate().filter_map(|(i,&b)|(b!=0).then_some(i as u32)).collect()}
// @route_split style_for
// Bit 1 asks K to refuse a parent and child width sum past u32 with -5.
// The add of route_split.rs then follows this build's overflow-checks:
// it panics with Rust's own message, or wraps and K answers wrapped.
let mut input=Input::style(plan,embed);
let at=3+5*plan.routes.len();
input.m[at]|=2;
let answer=match input.answer(ffi::web_split_style,"split_style") {
    Err(-5)=>{
        let _=std::hint::black_box(u32::MAX)+std::hint::black_box(1u32);
        input.m[at]&=!2;
        input.bytes(ffi::web_split_style,"split_style")
    }
    other=>other.unwrap_or_else(|n|panic!("split_style: {n}")),
};
String::from_utf8(answer).unwrap()
// @route_fragments fragment_href
let mut bytes=Input{m:vec![],data:source.as_bytes().to_vec()}.bytes(ffi::web_fragment_href,"fragment_href");
let status=bytes.remove(0);
let text=String::from_utf8(bytes).unwrap();
if status==0 {Ok(text)}else{Err(text)}
// @web_settings read
let Some(raw)=manifest.get("web_settings") else{return Ok(None)};
let app=manifest["app"]["id"].as_str().unwrap_or_default();
let bytes=history_shape(raw,app).bytes(ffi::web_settings_shape,"settings_shape");
if bytes[0]!=0{return Err(String::from_utf8(bytes[1..].to_vec()).unwrap())}
fn word(data:&mut &[u8])->u32{
    let (n,tail)=data.split_at(4);*data=tail;
    u32::from_le_bytes(n.try_into().unwrap())
}
fn string(data:&mut &[u8])->String{
    let size=word(data) as usize;
    let (s,tail)=data.split_at(size);*data=tail;
    std::str::from_utf8(s).unwrap().to_owned()
}
let mut data=&bytes[1..];
let version=NonZeroU32::new(word(&mut data)).unwrap();
let namespace=string(&mut data);
let mut slots=BTreeMap::new();
for _ in 0..word(&mut data){
    let name=string(&mut data);
    let mut from=vec![];
    for _ in 0..word(&mut data){
        let key=string(&mut data);
        let path=(0..word(&mut data)).map(|_|string(&mut data)).collect();
        from.push(Legacy{key,path});
    }
    slots.insert(name,Slot{from});
}
assert!(data.is_empty());
let settings=Self{namespace,version,slots};
let mut input=Input::default();
input.text(&settings.namespace);
input.m.push(plan.slots.len() as u32);
for slot in &plan.slots {
    input.m.push(slot.persist as u32|((slot.owner.is_some() as u32)<<1));
    input.text(plan.str(slot.name));
}
for (name,slot) in &settings.slots {
    input.text(name);
    input.m.push(slot.from.len() as u32);
    for source in &slot.from {input.text(&source.key);}
}
let message=input.string(ffi::web_settings_read,"settings_read");
if message.is_empty(){Ok(Some(settings))}else{Err(message)}
// @route_split pane
Input::split_site(plan,site).bytes(ffi::web_split_site,"pane")[0]!=0
// @route_split is_placeholder
Input::split_site(plan,site).bytes(ffi::web_split_site,"placeholder")[1]!=0
// @route_split modal
Input::split_site(plan,site).bytes(ffi::web_split_site,"modal")[2]!=0
// @route_split owns_modal_presentation
Input::split_site(plan,site).bytes(ffi::web_split_site,"owns_modal_presentation")[3]!=0
// @route_split owns_property
let row=Input::split_site(plan,site).bytes(ffi::web_split_site,"owns_property");
match property {
    PropId::NavigationSplit=>row[4]!=0,
    PropId::NavigationPresentation=>row[5]!=0,
    _=>false,
}
// @route_split width
let row=Input::split_site(plan,site).bytes(ffi::web_split_site,"split_width");
let bits=u64::from_le_bytes(row[6..].try_into().unwrap());
(bits!=0).then(||f64::from_bits(bits))
// @route_scroll entry_frame
let a=history_frame_input(plan,0);
let p=3+14*id.0 as usize;
match a.bytes(ffi::web_scroll_frames,"entry_frame")[id.0 as usize] {
    1=>Some(None),
    2=>Some(Some((RegionsId(a.m[p+1]),u64::from(a.m[p+9])))),
    _=>None,
}
// @route_scroll path_rules
let mut bytes=history_frame_input(plan,1).bytes(ffi::web_scroll_frames,"path_rules");
(bytes.remove(0)!=0).then(||String::from_utf8(bytes).unwrap())
// @route_scroll private_pattern
let mut bytes=history_frame_input(plan,2).bytes(ffi::web_scroll_frames,"private_pattern");
(bytes.remove(0)!=0).then(||String::from_utf8(bytes).unwrap())
// @route_scroll back_or_select
history_client_input(plan,false).bytes(ffi::web_scroll_client,"back_or_select")[0]!=0
// @route_scroll client
history_client_input(plan,false).bytes(ffi::web_scroll_client,"client")[1]!=0
// @route_scroll scalar_session
history_client_input(plan,true).bytes(ffi::web_scroll_client,"scalar_session")[2]!=0
// @route_scroll scroll_kinds
history_kinds(plan).bytes(ffi::web_scroll_kinds,"scroll_kinds").into_iter()
    .enumerate().filter_map(|(i,yes)|(yes!=0).then_some(i)).collect()
// @route_scroll shared_paths
let a=history_frame_input(plan,0);
let tags=a.bytes(ffi::web_scroll_frames,"scroll_frames");
history_shared(plan,kinds,&a.m,&tags).bytes(ffi::web_scroll_tree,"scroll_tree")[0]!=0
// @route_scroll dom_parent
let mut a=history_tree(plan);
a.m.extend([u32::MAX,history_parent(plan,parent,arm)]);
let v=a.bytes(ffi::web_scroll_tree,"dom_parent");
u32::from_le_bytes(v.try_into().unwrap()).checked_sub(1).map(NodesId)
// @route_scroll enabled
*plan.facts.scroll_retention.get_or_init(||{
    let tags=history_frame_input(plan,0).bytes(ffi::web_scroll_frames,"scroll_frames");
    history_enabled(plan,tags.contains(&2),scroll_kinds(plan).len()).bytes(ffi::web_scroll_enabled,"scroll_enabled")[0]!=0
})
// @route_scroll entry_depth
let bytes=history_depth(plan,code).bytes(ffi::web_scroll_mount,"entry_depth");
(bytes[0]!=0).then(||u64::from_le_bytes(bytes[1..].try_into().unwrap()))
// @route_scroll wire_mount
static MOUNT:std::sync::OnceLock<String>=std::sync::OnceLock::new();
let text=Input::new(&[0]).string(ffi::web_scroll_mount,"wire_mount");
let (mount,record)=text.split_once('\0').unwrap();
hooks.mount=MOUNT.get_or_init(||mount.into()).as_str();
hooks.record.push_str(record);
// @route_scroll entries
let tags=history_frame_input(plan,0).bytes(ffi::web_scroll_frames,"scroll_frames");
let args=Input::new(&[tags[id.0 as usize] as u32,0,0,0]);
(args.bytes(ffi::web_scroll_scope,"entries")[tabs_only as usize]!=0).then_some(())
// @route_scroll frame
if !enabled(plan){return None}
let depth=entry_depth(plan,code)?;
let id=scope.frame_region(depth)?;
let tags=history_frame_input(plan,0).bytes(ffi::web_scroll_frames,"scroll_frames");
let a=Input::new(&[tags[id.0 as usize] as u32,depth as u32,(depth>>32) as u32,scope.shift()]);
let row=a.bytes(ffi::web_scroll_scope,"frame");
(row[1]!=0).then(||u64::from_le_bytes(row[3..].try_into().unwrap()))
// @route_split literal_value
let row=history_literal(plan,value).bytes(ffi::web_split_property,"literal_value");
(row[0]!=0).then(||plan.str(StrId(u32::from_le_bytes(row[1..].try_into().unwrap()))))
// @route_split browser_default
let text=if matches!(property,PropId::NavigationSplit|PropId::NavigationHistory){value()}else{None};
history_default(property,text).bytes(ffi::web_split_property,"browser_default")[0]!=0
// @route_split push_placeholder_attr
let a=Input::new(&[3,split as u32,(prop==PropId::NavigationSplit) as u32,is_placeholder(plan,site) as u32]);
let value=a.string(ffi::web_split_property,"push_placeholder_attr");
if !value.is_empty(){attrs.push(value);}
// @route_split append_cold_modal_attrs
attrs.push_str(&history_attr(plan,site,node).string(ffi::web_split_property,"append_cold_modal_attrs"));
// @route_split selected
history_policy(plan,false).bytes(ffi::web_split_policy,"selected")[2]!=0
// @route_split active
history_policy(plan,census.fragment.is_some()).bytes(ffi::web_split_policy,"active")[3]!=0
// @route_split has_declaration
history_policy(plan,false).bytes(ffi::web_split_policy,"has_declaration")[0]!=0
// @route_split has_resizable
history_policy(plan,false).bytes(ffi::web_split_policy,"has_resizable")[1]!=0
// @route_split has_route_modal
history_policy(plan,false).bytes(ffi::web_split_policy,"has_route_modal")[4]!=0
// @route_split unwitnessed
let mut a=history_witness(plan);
let mut urls=documents.iter().peekable();
loop{
    a.m[2]=urls.peek().is_some() as u32;
    let reply=a.bytes(ffi::web_split_witness,"unwitnessed");
    match reply[0]{
        0=>return Ok(None),
        1=>{
            let (url,_)=urls.next().unwrap();
            let runner=crate::projection::boot(exact_plan::Plan::clone(plan),url)?;
            history_observe(&mut a,&runner);
        }
        _=>return Ok(Some(u32::from_le_bytes(reply[1..].try_into().unwrap()) as usize))
    }
}
// @route_split selected_stack
let (a,lists)=history_stack(plan,runner);
let bytes=a.bytes(ffi::web_split_stack,"selected_stack");
if bytes[0]==0{return None}
lists[u32::from_le_bytes(bytes[1..].try_into().unwrap()) as usize]
// @route_split visit_key
let bytes=history_key(value).bytes(ffi::web_split_stack,"visit_key");
(bytes[0]!=0).then(||String::from_utf8(bytes[1..].to_vec()).unwrap())
// @route_split cold_decl_split_info
let row=history_columns(plan,runner,key).bytes(ffi::web_split_columns,"cold_decl_split_info");
if row[0]==0{return None}
let spec=(row.len()>2).then(||(u32::from_le_bytes(row[2..6].try_into().unwrap()),u32::from_le_bytes(row[6..].try_into().unwrap())));
Some((spec,row[1] as usize))
// @route_split cold_modal
history_modal(plan,node,runner).bytes(ffi::web_split_modal,"cold_modal")[0]!=0
// @route_split stack_root
let a=Input{m:vec![2],data:node.props.str(PropId::NavigationKey).unwrap_or_default().as_bytes().to_vec()};
let row=a.bytes(ffi::web_split_stack,"stack_root");
if row[0]==0{return false}
let id=u64::from_le_bytes(row[1..].try_into().unwrap());
Input::new(&[3,runner.visit_location(id).is_some() as u32,runner.location_beneath(id).is_some() as u32])
    .bytes(ffi::web_split_stack,"stack_root_query")[0]!=0
// @route_instances instances
let reached=crate::resource::slots(plan);
let depth=Input::depths(plan,slots,enabled(plan)).bytes(ffi::web_instance_depths,"instance_depths");
let tasks=history_instance_input(plan,authored,census.development,slots,depth[1]!=0,depth[0]!=0)
    .bytes(ffi::web_instance_plan,"instance_plan");
let edit=|op:u32,i:usize,s:&str|Input{m:vec![op,i as u32],data:s.as_bytes().to_vec()}
    .string(ffi::web_instance_edit,"instance_edit");
let mut instrument=Census::default();
instrument.development=census.development;
instrument.session_selection=census.session_selection;
instrument.sites=census.sites.clone();
let mut runtime=String::new();
for row in tasks.chunks_exact(5){
    let op=u32::from(row[0]);
    let i=u32::from_le_bytes(row[1..].try_into().unwrap()) as usize;
    match op{
        1=>{
            let owner=plan.slots[reached[i] as usize].owner;
            let body=crate::resource::view(plan,None,owner,&mut instrument,true)?;
            view=code_replace(&view,&body,&edit(op,i,&body));
        }
        2=>view=edit(op,i,&view),
        3=>{
            let h=&authored.handlers[i];
            let body=crate::resource::expr(plan,plan.action(h.action).body)?;
            view=code_replace(&view,&body,&crate::control_emission::routed_payload(h.args.len,&body));
        }
        4|16=>{
            let pair=edit(op,i,"");
            let (from,to)=pair.split_once('\0').unwrap();
            view=code_replace(&view,from,to);
        }
        5=>return Ok(view),
        6=>view=route_frame(view,i)?,
        7=>runtime=kept::instances(plan,census.development,i!=0,startup,slots),
        8=>runtime=crate::bindings::scope_runtime(plan,&runtime,reached.len(),plan.router.is_some())?,
        9=>{
            let pair=edit(op,i,"");
            runtime=checked_route_hooks(runtime,&[pair.split_once('\0').unwrap()])?;
        }
        10=>head.push_str(&edit(op,i,std::str::from_utf8(&depth[2..]).unwrap())),
        11=>runtime=select_template(&runtime,&edit(op,i,""),i!=0),
        12=>head.push_str(&select_template(&runtime,&edit(op,i,""),i!=0)),
        13=>{
            let commit=edit(op,i,commit_call(i!=0,visit_state(plan)));
            *tail=kept::wire(std::mem::take(tail),&commit,slots.keeps())?;
        }
        14=>*tail=crate::bindings::scope_wire(tail)?,
        15=>return Ok(edit(op,i,&view)),
        _=>unreachable!()
    }
}
unreachable!()
// @route_kept frame_paths
let bytes=history_paths(plan,start_arm).bytes(ffi::web_kept_paths,"frame_paths");
let mut words=bytes.chunks_exact(4).map(|b|u32::from_le_bytes(b.try_into().unwrap()));
let mut paths=vec![];
while let Some(n)=words.next(){paths.push(words.by_ref().take(n as usize).map(ArmsId).collect());}
paths
// @route_kept slot_frame
let paths=frame_paths(plan,plan.slot(slot).owner?);
let bytes=history_frame(plan,&paths).bytes(ffi::web_kept_frame,"slot_frame");
(bytes[0]!=0).then(||(bytes[0] as usize,bytes[1..].chunks_exact(4)
    .map(|v|plan.str(plan.routes[u32::from_le_bytes(v.try_into().unwrap()) as usize].name)).collect()))
// @route_kept type_key
let bytes=history_type(plan,id,depth,seen).bytes(ffi::web_kept_type,"type_key");
if bytes[0]!=0{return Err(String::from_utf8(bytes[1..].to_vec()).unwrap())}
for row in bytes[33..].chunks_exact(36){
    seen.insert(u32::from_le_bytes(row[..4].try_into().unwrap()),row[4..].try_into().unwrap());
}
Ok(bytes[1..33].try_into().unwrap())
// @route_kept eligible
let flags=history_select(plan,false,false,check_sensitive,0).bytes(ffi::web_kept_select,"eligible_request");
if flags[2]==0{return Ok(vec![])}
let (input,rows)=history_candidates(plan,check_sensitive)?;
let mut slots=vec![];
for pair in input.bytes(ffi::web_kept_keys,"eligible").chunks_exact(8){
    let row=&rows[u32::from_le_bytes(pair[..4].try_into().unwrap()) as usize];
    let len=u32::from_le_bytes(pair[4..].try_into().unwrap()) as usize;
    slots.push(OwnSlot{index:row.index,depth:row.depth,key:(row.key.0.clone(),&row.key.1[..len],row.key.2)});
}
Ok(slots)
// @route_kept scope_key
let slots=eligible(plan,true)?;
let bytes=history_scope(plan,&slots).bytes(ffi::web_kept_scope,"scope_key");
Ok((String::from_utf8(bytes[1..].to_vec()).unwrap(),bytes[0]!=0))
// @route_kept session
let (key,own)=scope_key(plan)?;
Ok(history_session(plan,source,dev,&key,own).string(ffi::web_kept_session,"kept_session"))
// @route_kept wire
if tail.len()+commit.len()>1<<23 {
    return Input::hook_parts(tail,commit,own,1<<23);
}
let mut a=Input::new(&[own as u32,commit.len() as u32]);
a.data.extend(commit.bytes());a.data.extend(tail.bytes());
let bytes=a.bytes(ffi::web_kept_wire,"kept_wire");
let text=String::from_utf8(bytes[1..].to_vec()).unwrap();
if bytes[0]==0{Ok(text)}else{Err(text)}
// @route_kept select
let mut a=history_select(plan,dev,instances,true,0);
let reply=a.bytes(ffi::web_kept_select,"kept_select");
let kept=if reply[0]!=0{eligible(plan,true)?}else{Vec::new()};
a.m[8]=kept.len() as u32;
let ordinary=a.bytes(ffi::web_kept_select,"kept_ordinary")[1]!=0;
Ok(Self{kept,ordinary})
// @route_kept keeps
history_depths(self,0).bytes(ffi::web_kept_select,"keeps")[0]!=0
// @route_kept kept_depth
let bytes=history_depths(self,reached_index).bytes(ffi::web_kept_select,"kept_depth");
(bytes[1]!=0).then_some(bytes[1] as usize)
// @route_kept build_note
let site=visit_writes::first_sensitive_field(plan)?;
let slots=eligible(plan,false).ok()?;
let mut a=Input::new(&[plan.router.is_some() as u32,1,slots.len() as u32,crate::route_scroll::path_rules(plan).is_some() as u32]);
a.m.extend(plan.slots.iter().map(|s|s.owner.is_some() as u32));
let message=a.string(ffi::web_kept_note,"kept_note");
if message.is_empty(){return None}
let id=exact_diag::Id{name:"web.kept-values-disabled",class:exact_diag::Class::Finding,
    severity:exact_diag::Severity::Warning,title:"Kept values are off"};
let mut note=exact_diag::Diagnostic::new(id,message);
note.range=crate::provenance::range(map,site,app).ok();
note.doc="llp/1172.007.000-the-web-route-session.spec.md#9-decisions".into();
Some(note)
