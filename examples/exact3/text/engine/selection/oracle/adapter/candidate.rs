    let hang=!fits_line&&!has_any&&p.after_hanging_space_with(end,p.settings);
    let wrap=!fits_line&&!has_any&&!hang&&b.kind==BreakKind::Forced&&wrap_before_newline(p,start,end,used,width);
    match engine_k::te_classify_candidate(b.kind as u32,has_any,fits_line,hang,wrap).unwrap(){
        0=>CandidateAction::Skip,1=>CandidateAction::Stop,
        code=>CandidateAction::Push{emergency:code&4!=0,stop:code&8!=0,wrap_newline:code&16!=0}
    }
