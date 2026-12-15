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
