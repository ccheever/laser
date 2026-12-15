pub(crate) fn viewport_meta(plan:&Plan,fragment:bool)->Result<String,(usize,String)> {
    use crate::webnodes_k::ffi;
    let root=plan.nodes.iter().position(|node|node.parent.is_none())
        .map_or(u32::MAX,|i|u32::try_from(i).unwrap());
    let mut content=String::new();
    for (field,id,key,choices) in [
        (0,PropId::ViewportFit,"viewport-fit","auto, contain, cover"),
        (1,PropId::InteractiveWidget,"interactive-widget","resizes-content, resizes-visual, overlays-content"),
    ] {
        let mut rows=Vec::new();
        let mut text=Vec::new();
        for (site,node) in plan.nodes.iter().enumerate() {
            for b in node.bindings.iter().map(|b|plan.binding(b))
                .filter(|b|b.kind==exact_plan::BindingKind::Prop && b.id==id as u16) {
                let js=lower(plan,b.expr,&Scope::default()).unwrap_or_default();
                let mut bytes=vec![0;js.len()];
                let n=ffi::web_nodes_literal(js.as_bytes(),&mut bytes).unwrap();
                bytes.truncate(usize::try_from(n).unwrap_or_default());
                rows.extend([u32::try_from(site).unwrap(),field,u32::from(n>=0),
                    text.len().try_into().unwrap(),bytes.len().try_into().unwrap()]);
                text.extend(bytes);
            }
        }
        let mut detail=[0;2];
        let mut buf=[0;96];
        let n=ffi::web_nodes_viewport(&rows,&text,root,fragment,&mut detail,&mut buf).unwrap();
        if !rows.is_empty(){crate::nodes_adapter::called("viewport")}
        if n==-3 {
            let why=match detail[1] {
                1=>format!("{key} belongs on the first root of a standalone document"),
                2=>format!("{key} needs constant document metadata"),
                3=>{
                    // Find the first rejected binding when a site has multiple rows.
                    let failed=(5..=rows.len()).step_by(5).find(|&len|
                        ffi::web_nodes_viewport(&rows[..len],&text,root,fragment,&mut [0;2],&mut buf).unwrap()==-3
                    ).unwrap();
                    let start=rows[failed-2] as usize;
                    let end=start+rows[failed-1] as usize;
                    let value=std::str::from_utf8(&text[start..end]).unwrap();
                    format!("{key} conflicts or has an invalid value {value:?}; choose one of {choices}")
                },
                _=>unreachable!()
            };
            return Err((detail[0] as usize,why))
        }
        content.push_str(std::str::from_utf8(&buf[..usize::try_from(n).unwrap()]).unwrap());
    }
    Ok(content)
}
