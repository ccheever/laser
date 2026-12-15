fn view_events(c:&Component, text:&mut Vec<u8>, rows:&mut Vec<u32>) {
    for size in [c.resources.len(),c.mutations.len(),
        c.tasks.len(),c.sequences.len(),c.tools.len(),c.provides.len(),c.injects.len(),
        c.params.list.len(),usize::from(!c.anatomy.is_empty())] {
        rows.extend([0,size as u32,0,0]);
    }
    rows.extend([4,c.view.len() as u32,0,0]);
    for n in Node::walk(&c.view) {
        match n {
            Node::Element{tag,attrs,..}=>{
                rows.extend([5,0,text.len() as u32,tag.len() as u32]);
                text.extend(tag.as_bytes());
                for a in attrs {
                    let ident=a.value.walk().any(|e|matches!(e,Expr::Ident(id,_) if id==contract_syntax::EXACT_RM_RESOURCE));
                    let handler=contract_analyze::is_handler(&a.name,&a.value);
                    let auto=matches!(&a.value,Expr::Str(s,_) if s=="auto");
                    rows.extend([6,u32::from(ident)+2*u32::from(handler)+4*u32::from(auto),
                        text.len() as u32,a.name.len() as u32]);
                    text.extend(a.name.as_bytes());
                }
            },
            Node::WithStyle{body,..}=>{
                rows.extend([7,1,0,0,4,body.len() as u32,0,0]);
            }
            Node::Use{..}|Node::Children{..}=>rows.extend([7,0,0,0]),
            Node::When{..}|Node::Each{..}|Node::Match{..}=>rows.extend([8,0,0,0]),
            Node::Let{..}=>rows.extend([9,0,0,0]),
            _=>rows.extend([10,0,0,0])
        }
    }
}
