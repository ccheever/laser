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

pub(crate) fn heading_tag(props:&PropList)->Result<Option<String>,String>{
    let level=props.heading();
    let mut buf=[0;2];
    let n=crate::webnodes_k::ffi::web_nodes_heading(level.is_some(),
        level.and_then(|n|u32::try_from(n).ok()).unwrap_or(0),&mut buf).unwrap();
    match n {
        0=>Ok(None),
        2=>Ok(Some(String::from_utf8(buf.to_vec()).unwrap())),
        -3=>Err("Heading level must be 1 to 6".into()),
        _=>unreachable!(),
    }
}
pub(crate) fn default_css(kind:NodeType,explicit_overflow:bool)->&'static str {
    let value=crate::nodes_adapter::bytes(128, |b|
        crate::webnodes_k::ffi::web_nodes_css(kind as u32,explicit_overflow,b));
    match value.as_str() {
        ""=>"", "overflow-y:auto;"=>"overflow-y:auto;",
        crate::drawing::WRAPPER=>crate::drawing::WRAPPER, _=>unreachable!()
    }
}
