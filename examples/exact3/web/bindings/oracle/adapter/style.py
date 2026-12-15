"""Replace the guarded portions of Site::binding in the scratch package."""
def replace(path):
    s=path.read_text()
    a=s.index('        if crate::mode::pin(b)')
    b=s.index('            let row = style;',a)
    s=s[:a]+'''        let flags=b.written as u32
            | (((tag=="option") as u32)<<1) | (((tag=="hr") as u32)<<2)
            | (((tag=="pattern") as u32)<<3) | ((plan.facts.motion.enabled() as u32)<<4)
            | ((crate::projection::STYLES.iter().any(|(s,..)| *s as u16==b.id) as u32)<<5)
            | ((census.pointer.binding(id.0) as u32)<<6);
        let policy=crate::web_k::web_bindings_style_action(b.id.into(),flags).unwrap();
        let action=policy&7;
        if action==0 {return Ok(())}
        if action==1 {
'''+s[b:]
    a=s.index('        let translation = matches!')
    b=s.index('                if let Some(css_expr)',a)
    s=s[:a]+'''        if action==2 || action==3 {
            if action==3 {
'''+s[b:]
    s=s.replace('if census.pointer.binding(id.0) {','if action==4 {')
    s=s.replace('style == StyleId::BackgroundColor','policy&8!=0')
    a=s.index('        if plan.facts.motion.enabled()')
    b=s.index('            && crate::active::reads_state',a)
    s=s[:a]+'''        if policy&16!=0
'''+s[b:]
    a=s.index('            if style == StyleId::Translate')
    b=s.index('                if !pixels',a)
    s=s[:a]+'''            if policy&32!=0 {
                let pixels=value.as_str().is_some_and(|s|crate::web_k::web_bindings_css(s.as_bytes()).unwrap()&2!=0);
'''+s[b:]
    s=s.replace('style == StyleId::TextColor','policy&128!=0').replace('style == StyleId::Transition','policy&64!=0')
    s=s.replace('serde_json::from_str::<String>(&css).is_ok()','crate::web_k::web_bindings_css(css.as_bytes()).unwrap()&1!=0')
    path.write_text(s)
