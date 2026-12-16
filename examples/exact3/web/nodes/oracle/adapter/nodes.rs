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

pub(crate) fn element<'a>(
    plan:&exact_plan::Plan,kind:NodeType,props:&'a PropList,
)->Result<(&'a str,&'static str),String>{
    let role=props.str(PropId::AccessibilityRole).unwrap_or_default();
    let ty=props.str(PropId::Type).unwrap_or_default();
    let semantic=props.str(PropId::SemanticTag);
    let source=props.str(PropId::ImageSource).unwrap_or_default();
    let mut detail=[0;3];
    let result=crate::nodes_adapter::bytes(512+semantic.unwrap_or_default().len(),|b|
        crate::webnodes_k::ffi::web_nodes_select(kind as u32,ty.as_bytes(),role.as_bytes(),
            source.as_bytes(),semantic.unwrap_or_default().as_bytes(),
            props.contains(PropId::Value)||props.contains(PropId::Start),props.contains(PropId::Editable),
            props.str(PropId::Href).is_some(),semantic.is_some(),&mut detail,b));
    crate::nodes_adapter::detail("element");
    if detail[0]==2{return Err(result)}
    if detail[2]!=0{super::props::symbol(plan,source)?;}
    let ns=[HTML,SVG][detail[0] as usize];
    // The Rust API borrows its result. Reborrow the admitted string
    // from its original lifetime rather than leaking the K output.
    let tag=match result.as_str(){
        "a"=>"a","div"=>"div","exact-slot"=>"exact-slot","svg"=>"svg",
        s if Some(s)==semantic=>semantic.unwrap(),
        s=>{
            let row=if kind==NodeType::Control {
                crate::nodes_adapter::row(1,detail[1].into())
            }else{
                crate::nodes_adapter::row(0,kind as u32)
            };
            assert_eq!(s,row.name);
            row.name.as_str()
        }
    };
    Ok((tag,ns))
}
