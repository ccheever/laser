fn k_element(group: usize, index: u32) -> Disposition {
    let r=crate::nodes_adapter::row(group,index);
    match r.tags[0] {
        0=>Disposition::Element(&r.name,HTML),
        1=>Disposition::Element(&r.name,SVG),
        2=>Disposition::Behaviour(&r.name),
        3=>Disposition::NotYet(&r.name),
        _=>unreachable!(),
    }
}

pub(crate) fn disposition(kind: NodeType) -> Disposition {
    k_element(0,kind as u32)
}
pub(crate) fn control_row(kind: exact_kernel_style::ControlKind) -> Disposition {
    k_element(1,kind as u32)
}
pub(crate) fn is_void(tag: &str) -> bool {
    crate::webnodes_k::ffi::web_nodes_void(tag.as_bytes()).unwrap()
}
pub(crate) fn keep_style(tag: &str, id: u16, written: bool) -> bool {
    crate::webnodes_k::ffi::web_nodes_keep_style(tag.as_bytes(),id.into(),written).unwrap()
}
pub(crate) fn inline_run(tag: &str, href: bool) -> &str {
    let s=crate::nodes_adapter::bytes(tag.len()+4, |dst|
        crate::webnodes_k::ffi::web_nodes_inline(tag.as_bytes(),href,dst));
    match s.as_str() {
        "a"=>"a","span"=>"span",other=>{assert_eq!(other,tag);tag}
    }
}
