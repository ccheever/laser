    let ids:Vec<_>=app.packages.iter().map(|p|p.source_id).collect();
    let mut b=Packet::new(0);
    let homes:Vec<_>=app.packages.iter().map(|p|b.string(&p.home)).collect();
    let list=b.list(&homes);
    let mut pos=[0];
    let message=buffer(|dst|cli_k::cli_fp_package_text(&b.0,list,&ids,e.span.source_id,e.span.line,e.message.as_bytes(),&mut pos,dst).unwrap()).unwrap();
    exact_forma::Diagnostic {id:e.id,message,line:pos[0],col:e.span.col}
