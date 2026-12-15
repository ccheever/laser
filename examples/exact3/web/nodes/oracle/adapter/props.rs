pub(crate) fn disposition(id: PropId) -> Disposition {
    use Disposition::*;
    use Printer as P;
    use Target as T;
    let r=crate::nodes_adapter::row(2,id as u32);
    let name=r.name.as_str();
    let printer=[P::String,P::Number,P::Boolean,P::Presence,P::InversePresence,P::Tokens,
        P::Reference,P::References,P::Image,P::Media,P::Href][r.tags[1] as usize];
    let target=[T::Any,T::Input,T::FormControl,T::Disableable,T::Field,T::Value,T::Button,
        T::HtmlButton,T::Dialog,T::TableHeader,T::Image,T::Media,T::Video,T::Link,
        T::Svg(&r.svg)][r.tags[2] as usize];
    match r.tags[0] {
        0=>Attribute(name,printer,target),
        1=>List(name,printer),
        2=>AtSite(name,SiteValue::GroupedSeparator),
        3=>Text,4=>Element,5=>Route,6=>Metadata(name),7=>Elsewhere(name),
        8=>Inert(name),9=>Behaviour(name),10=>NotYet(name),_=>unreachable!()
    }
}
pub(crate) fn is_presence(id: PropId) -> bool {
    crate::webnodes_k::ffi::web_nodes_presence(id as u32).unwrap()
}
pub(crate) fn omitted(id: PropId,value: &str) -> bool {
    crate::webnodes_k::ffi::web_nodes_omitted(id as u32,value.as_bytes()).unwrap()
}
pub(crate) fn exact_link_window(target: &str) -> Option<&'static str> {
    let s=crate::nodes_adapter::bytes(5, |dst|
        crate::webnodes_k::ffi::web_nodes_window(target.as_bytes(),dst));
    match s.as_str() {
        ""=>None, "new"=>Some("new"), "auto"=>Some("auto"), "reuse"=>Some("reuse"), _=>unreachable!()
    }
}
pub(crate) fn merge_noopener(rel: Option<&str>) -> String {
    let s=rel.unwrap_or("");
    crate::nodes_adapter::bytes(s.len()+9, |dst|
        crate::webnodes_k::ffi::web_nodes_noopener(s.as_bytes(),dst))
}

pub(crate) fn default_loading(plan:&Plan,site:usize)->Option<&'static str>{
    let priority=literal(plan,site,PropId::Fetchpriority);
    let s=crate::nodes_adapter::bytes(5,|b|crate::webnodes_k::ffi::web_nodes_loading(
        has_prop(plan,site,PropId::Loading),priority.as_deref().unwrap_or("").as_bytes(),b));
    match s.as_str(){""=>None,"eager"=>Some("eager"),"lazy"=>Some("lazy"),_=>unreachable!()}
}
pub(crate) fn editor_scope(control:bool,editable:bool)->Result<(),String>{
    let why=crate::nodes_adapter::bytes(100,|b|
        crate::webnodes_k::ffi::web_nodes_editor(control,editable,b));
    if why.is_empty(){Ok(())}else{Err(why)}
}
fn k_binding(binding:&exact_plan::BindingsRow)->u32 {
    crate::webnodes_k::ffi::web_nodes_binding_kind(binding.id.into(),
        binding.kind==exact_plan::BindingKind::Prop).unwrap()
}
pub(crate) fn inert_binding(binding:&exact_plan::BindingsRow)->bool{k_binding(binding)&1!=0}
pub(crate) fn hatch(binding:&exact_plan::BindingsRow)->bool{k_binding(binding)&2!=0}
pub(crate) fn dataset(binding:&exact_plan::BindingsRow)->bool{k_binding(binding)&4!=0}

fn k_url(source:&str,sink:crate::sanitize::UrlSink)->Result<(),String>{
    let why=crate::nodes_adapter::bytes(200+2*source.len(),|b|
        crate::webnodes_k::ffi::web_nodes_url_error(source.as_bytes(),sink as u32,b));
    crate::nodes_adapter::detail("url");
    if why.is_empty(){Ok(())}else{Err(why)}
}
pub(crate) fn image_url(source:&str)->Result<(),String>{k_url(source,crate::sanitize::UrlSink::ImageSrc)}
pub(crate) fn media_url(source:&str)->Result<(),String>{k_url(source,crate::sanitize::UrlSink::MediaSrc)}
pub(crate) fn href_url(source:&str)->Result<(),String>{k_url(source,crate::sanitize::UrlSink::Href)}
pub(crate) fn href_url_for(source:&str,sink:crate::sanitize::UrlSink)->Result<(),String>{k_url(source,sink)}

fn k_guard(sink:u32,table:&str)->String{
    crate::nodes_adapter::bytes(4096+table.len()*6,|dst|
        crate::webnodes_k::ffi::web_nodes_guard_script(sink,table.as_bytes(),dst))
}
fn k_table(plan:&Plan)->String {
    if plan.facts.asset_urls.is_empty(){String::new()}else{serde_json::to_string(&*plan.facts.asset_urls).unwrap()}
}
pub(crate) fn image_runtime(plan:&Plan)->String{k_guard(1,&k_table(plan))}
pub(crate) fn media_runtime(plan:&Plan)->String{k_guard(2,&k_table(plan))}
pub(crate) fn href_runtime()->String{k_guard(0,"")}

pub(crate) fn binding(plan:&exact_plan::Plan,site:usize,id:PropId)->Option<exact_plan::BindingsRow>{
    let node=plan.node(exact_plan::NodesId(site.try_into().unwrap()));
    let props:Vec<_>=node.bindings.iter().map(|b|plan.binding(b))
        .filter(|b|b.kind==exact_plan::BindingKind::Prop).collect();
    let rows=props.iter().enumerate().flat_map(|(i,b)|[u32::from(b.id),u32::try_from(i).unwrap()])
        .collect::<Vec<_>>();
    let index=crate::webnodes_k::ffi::web_nodes_binding(id as u32,&rows).unwrap();
    let slot=usize::try_from(index).unwrap().checked_sub(1)?;
    props.into_iter().nth(slot)
}
pub(crate) fn literal(plan:&Plan,site:usize,id:PropId)->Option<String>{
    let value=lower(plan,binding(plan,site,id)?.expr,&Scope::default()).ok()?;
    let mut dst=vec![0;value.len()];
    let n=crate::webnodes_k::ffi::web_nodes_literal(value.as_bytes(),&mut dst).unwrap();
    if n==-3{return None}
    dst.truncate(usize::try_from(n).unwrap());
    Some(String::from_utf8(dst).unwrap())
}
pub(crate) fn hatch_word(plan:&exact_plan::Plan,code:exact_plan::Code)->Option<&str>{
    let mut ops=Vec::new();
    for op in exact_plan::bytecode::instructions(plan.code(code)).take(3){
        match op.ok()? {
            i if i.op==exact_plan::Opcode::Str=>ops.extend([1,i.args[0] as u32]),
            i if i.op==exact_plan::Opcode::Return=>ops.extend([2,0]),
            _=>ops.extend([0,0]),
        }
    }
    let id=crate::webnodes_k::ffi::web_nodes_hatch_word(&ops).unwrap();
    Some(plan.str(exact_plan::StrId(id.try_into().ok()?)))
}

pub(crate) fn symbol(plan:&exact_plan::Plan,source:&str)->Result<(String,String),String>{
    let icon=(!plan.icons.is_empty()).then(||
        exact_plan_kernel_helpers::bridge::icon_source(plan,PropId::ImageSource,source.into()));
    let source=icon.as_ref().and_then(PropValue::as_str).unwrap_or(source);
    let art=|op|->Result<String,String>{
        let mut buf=vec![0;512+source.len()];
        loop {
            let n=crate::webnodes_k::ffi::web_nodes_art(source.as_bytes(),op,&mut buf).unwrap();
            crate::nodes_adapter::detail("symbol");
            if n==-1 {
                buf.resize(buf.len().checked_mul(2).unwrap(),0);
                continue;
            }
            if n==-3 {
                return Err(crate::nodes_adapter::bytes(source.len()+180,|out|
                    crate::webnodes_k::ffi::web_nodes_art_error(source.as_bytes(),out)));
            }
            buf.truncate(usize::try_from(n).unwrap());
            return Ok(String::from_utf8(buf).unwrap());
        }
    };
    Ok((art(0)?,art(1)?))
}

fn prop_flags(plan:&Plan,inputs:bool)->u32 {
    let mut rows=Vec::new();
    for b in plan.view_bindings().filter(|b|b.kind==exact_plan::BindingKind::Prop){
        let reads=inputs && matches!(PropId::from_wire(b.id),Some(PropId::Editable|PropId::RetainFocus))
            && crate::active::reads_state(plan,b.expr);
        let depends=inputs && dataset(&b) && crate::active::depends(plan,b.expr);
        rows.extend([u32::from(b.id),u32::from(reads)+2*u32::from(depends)]);
    }
    let flags=crate::webnodes_k::ffi::web_nodes_live(&rows,false,false,false,false).unwrap();
    assert_ne!(flags,u32::MAX);
    flags
}
pub(crate) fn offsets(plan:&Plan)->bool {prop_flags(plan,false)&1!=0}
pub(crate) fn live(plan:&Plan)->bool {prop_flags(plan,true)&2!=0}

pub(crate) fn data_name(word:&str)->Result<String,String>{
    let mut buf=vec![0;5+word.len()];
    let n=crate::webnodes_k::ffi::web_nodes_data_name(word.as_bytes(),&mut buf).unwrap();
    if n==-3 {
        return Err(if contract_lower::dataset::is_word(word){
            format!("data-{word} is reserved by the web host; choose another data word")
        }else{format!("data-{word} needs lowercase words separated by hyphens")});
    }
    assert_eq!(n as usize,buf.len());
    Ok(String::from_utf8(buf).unwrap())
}
pub(crate) fn record_hero_preload(plan:&Plan,site:usize,tag:&str,node:&exact_core_engine::SsrNode<'_>,
    preloads:&mut Vec<String>) {
    let priority=node.props.str(PropId::Fetchpriority).unwrap_or_default();
    let raw=node.props.str(PropId::ImageSource).unwrap_or_default();
    let resolved=crate::assets::url_for(plan,raw);
    let mut store=String::new();
    let ends=preloads.iter().map(|s|{store.push_str(s);u32::try_from(store.len()).unwrap()}).collect::<Vec<_>>();
    let value=crate::nodes_adapter::bytes(resolved.len(),|out|crate::webnodes_k::ffi::web_nodes_preload(
        tag.as_bytes(),priority.as_bytes(),raw.as_bytes(),resolved.as_bytes(),store.as_bytes(),
        literal(plan,site,PropId::ImageSource).is_some(),&ends,out));
    if !value.is_empty(){preloads.push(value)}
}
