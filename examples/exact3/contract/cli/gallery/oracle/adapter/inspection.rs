fn view_loan(runner:&BakedSession, ids:&[ViewId])->(Vec<u32>,Vec<u8>) {
    let mut rows=Vec::new();
    let mut text=Vec::new();
    for &id in ids {
        let node=runner.tree().node(id).unwrap();
        let kind=match node.node_type {
            NodeType::Text=>1,NodeType::Pressable=>2,NodeType::TextInput=>3,
            NodeType::Control=>4,NodeType::ScrollView=>5,NodeType::List=>6,_=>0,
        };
        rows.extend([u32::try_from(node.children().len()).unwrap(),kind,
                     matches!(node.style.display,Display::None) as u32]);
        for prop in [PropId::AccessibilityRole,PropId::TestId,PropId::AccessibilityLabel,
                     PropId::Title,PropId::Placeholder,PropId::Text,PropId::Type] {
            rows.push(u32::try_from(text.len()).unwrap());
            if let Some(value)=node.props.str(prop) {
                rows.push(value.len().try_into().unwrap());
                text.extend_from_slice(value.as_bytes());
            } else {
                rows.push(u32::MAX);
            }
        }
        let f=runner.frame(id);
        rows.extend([f.x.to_bits(),f.y.to_bits(),f.width.to_bits(),f.height.to_bits()]);
    }
    (rows,text)
}

fn inspect_preview(runner:&BakedSession, ids:&[ViewId], span:Span, width:f32)
    -> (Vec<serde_json::Value>,Vec<serde_json::Value>,Vec<serde_json::Value>) {
    let (rows,text)=view_loan(runner,ids);
    let mut state=vec![0;ids.len()*4];
    let mut dst=vec![0;text.len().max(64)];
    loop {
        let n=kview::cli_preview_inspect(&rows,&text,width.to_bits(),&mut state,&mut dst).unwrap();
        if n==-1 && dst.len()<u32::MAX as usize {
            dst.resize(dst.len().saturating_mul(2).min(u32::MAX as usize),0);
            continue;
        }
        dst.truncate(n.try_into().unwrap());
        break;
    }
    let mut tree=Vec::new();
    let mut diagnostics=Vec::new();
    let mut overflow=Vec::new();
    let round=|v:f32|f64::from_bits(kview::cli_preview_round(v.to_bits()).unwrap());
    for (&id,s) in ids.iter().zip(state.chunks_exact(4)) {
        let node=runner.tree().node(id).unwrap();
        let test=node.props.str(PropId::TestId);
        let kind=node.node_type.name();
        let frame=runner.frame(id);
        if s[1]&8!=0 {
            let at=test.map(|t|format!("`{kind}` testId=\"{t}\""))
                .unwrap_or_else(||format!("`{kind}` #{id}"));
            diagnostics.push(preview_diag("preview-a11y-empty-label",
                &format!("{at} has no accessible label (no text, `aria-label`, or `a11y-merge=true` content)"),span));
        }
        if s[1]&4!=0 {
            let start=s[2] as usize;
            let label=(s[3]!=0).then(||std::str::from_utf8(&dst[start..start+s[3] as usize]).unwrap());
            tree.push(serde_json::json!({
                "type":kind,"role":node.props.str(PropId::AccessibilityRole),"testId":test,"label":label,
                "frame":{"x":round(frame.x),"y":round(frame.y),"w":round(frame.width),"h":round(frame.height)}
            }));
        }
        if s[1]&16!=0 {
            overflow.push(serde_json::json!({
                "type":kind,"testId":test,"right":round(frame.x+frame.width),"viewportWidth":round(width)
            }));
        }
    }
    (tree,diagnostics,overflow)
}
