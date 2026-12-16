    let (mut names,mut ends)=(Vec::new(),Vec::new());
    for f in families {
        names.extend(f.as_bytes());
        ends.push(u32::try_from(names.len()).unwrap());
    }
    let mut index=0;
    loop {
        let size=cli_k::cli_snapshot_gallery(index,&names,&ends).unwrap();
        if size==0 {return Ok(());}
        let width=f64::from(size>>16)/2.;
        let height=f64::from(size&65535)/2.;
        let result=BakedSession::boot(plan.clone(),NoData,BootOptions{
            viewport:Viewport::sized(width,height),..BootOptions::default()
        });
        let (mut nodes,mut text)=(Vec::new(),Vec::new());
        let mut why=String::new();
        match &result {
            Err(e)=>why=format!("{e:?}"),
            Ok(runner)=>for node in runner.tree().preorder_nodes(){
                nodes.extend([u32::try_from(node.children().len()).unwrap(),node.node_type as u32,
                              u32::from(node.style.display==Display::None)]);
                for id in [PropId::Type,PropId::SemanticTag] {
                    text.extend(node.props.str(id).unwrap_or("").as_bytes());
                    nodes.push(u32::try_from(text.len()).unwrap());
                }
            },
        }
        let name=plan.snapshot_entry.as_bytes();
        let mut dst=vec![0;name.len()+why.len()+384];
        let n=cli_k::cli_snapshot_preview(index,name,result.is_err(),why.as_bytes(),&nodes,&text,&mut dst).unwrap();
        if n!=0 {
            dst.truncate(usize::try_from(n).unwrap());
            return Err(vec![refusal("snapshot-inline",String::from_utf8(dst).unwrap(),span)]);
        }
        index+=1;
    }
}
