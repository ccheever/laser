fn referenced_styles(file:&File)->(Vec<u8>,Vec<CompileError>){
    let (text,ends,tags,spans)=snapshot_classes(file);
    let mut keep=vec![0;file.styles.len()];
    let mut issues=vec![0;tags.len()];
    assert!(cli_k::cli_snapshot_styles(&text,&ends,&tags,&mut keep,&mut issues).unwrap());
    let errors=issues.into_iter().zip(spans).filter_map(|(code,span)|{
        let message=match code {
            0=>return None,
            1=>"choose named styles with `class=(condition ? A : B)`",
            2=>"write a style name or `class=(condition ? A : B)`",
            _=>unreachable!(),
        };
        Some(refusal("snapshot-class",message,span))
    }).collect();
    (keep,errors)
}
