    if cli_k::sibling::cli_retired(error.id.as_bytes()).unwrap() {
        let retired=contract_syntax::migrate::retired_edits(text);
        if let Some((start,end))=range {
            let starts:Vec<_>=retired.iter().map(|item|item.0 as u64).collect();
            let mut indices=vec![0;starts.len()];
            let mut title=vec![0;error.id.len()+32];
            let result=cli_k::sibling::cli_retired_edits(error.id.as_bytes(),start as u64,end as u64,
                &starts,&mut indices,&mut title).unwrap();
            if result!=0 {
                let packed=u64::try_from(result).unwrap();
                title.truncate((packed>>32)as usize);
                let replacements=indices[..packed as u32 as usize].iter().map(|&i|{
                    let (start,end,text)=retired[i as usize].clone();
                    TextReplacement{start,end,text}
                }).collect();
                return vec![DiagnosticFix{title:String::from_utf8(title).unwrap(),
                    applicability:FixApplicability::MachineApplicable,files:vec![FileReplacement{
                        file:file_display.to_owned(),revision:sha256_revision(text),replacements}]}];
            }
        }
    }
