    let ids:Vec<_>=app.packages.iter().map(|p|p.source_id).collect();
    let pos=cli_k::cli_fp_packaged(&ids,e.span.source_id,e.span.line).unwrap();
    let message=match pos>>32 {
        0=>e.message,
        k=>format!("{}: {}",app.packages[(k-1) as usize].home,e.message)
    };
    exact_forma::Diagnostic {id:e.id,message,line:pos as u32,col:e.span.col}
