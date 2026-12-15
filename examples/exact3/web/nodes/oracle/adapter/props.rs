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
