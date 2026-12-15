fn style_catalogue(v:&at_views::Views,jobs:&[u32])->Vec<u8> {
    let mut out=vec![0;jobs.len()/3];
    let n=crate::at_bridge::at_selection_style_catalogue(&v.bindings,jobs,&mut out).unwrap();
    assert_eq!(n as usize,out.len());
    out
}

fn theme_words(plan:&exact_plan::Plan,v:&at_views::Views)->Vec<u8> {
    let mut out=vec![0;plan.strings.len()];
    let rows=at_views::theme_rows(plan);
    let n=crate::at_bridge::at_selection_theme_words(&v.spans,&v.text,&rows,&mut out).unwrap();
    assert_eq!(n as usize,out.len());
    out
}

fn presentation_flags(plan:&exact_plan::Plan,jobs:&[u32],catalogue:&[u8])->Vec<u8> {
    let t=at_views::bytecode::Tables::new(plan);
    let mut work=vec![0;t.p.len()];
    let mut values=vec![0;2*(t.p.len()+plan.code.len())+8];
    let mut text=vec![0;t.text.len()];
    let mut out=vec![0;catalogue.len()];
    loop {
        let n=crate::at_bridge::at_selection_presentation_flags(&t.p,&t.text,&plan.code,jobs,catalogue,
            &mut work,&mut values,&mut text,&mut out).unwrap();
        if n==u32::MAX {values.resize(values.len().checked_mul(2).unwrap(),0);continue}
        assert_eq!(n as usize,out.len());
        return out
    }
}

fn stamp_answers(plan:&exact_plan::Plan,v:&at_views::Views,jobs:&[u32])->Vec<u8> {
    let sites=at_views::sites(plan);
    let catalogue=style_catalogue(v,jobs);
    let metrics=theme_words(plan,v);
    let providers=presentation_flags(plan,jobs,&catalogue);
    let n=plan.bindings.len();
    let mut facts=vec![0;sites.len()+15*n];
    let mut rows=vec![0;8+4*n];
    let mut keys=vec![0;n];
    let mut walk=vec![0;2*sites.len()+4];
    let mut answers=vec![0;providers.len()];
    loop {
        let used=crate::at_bridge::at_selection_stamp_answers(&v.nodes,&v.bindings,&plan.code,&v.spans,&v.text,
            &sites,jobs,&providers,&metrics,&mut facts,&mut rows,&mut keys,&mut walk,&mut answers).unwrap();
        if used==u32::MAX {walk.resize(walk.len().checked_mul(2).unwrap(),0);continue}
        assert_eq!(used as usize,answers.len());
        return answers
    }
}

fn style_jobs(plan:&exact_plan::Plan,v:&at_views::Views,scope:&[u8],pan:&[u8])->Vec<u32> {
    let mut jobs=vec![0;plan.nodes.iter().map(|n|n.bindings.len as usize*3).sum()];
    let used=crate::at_bridge::at_selection_style_requests(&v.nodes,&v.bindings,scope,pan,&mut jobs).unwrap();
    jobs.truncate(used as usize);
    assert_eq!(jobs.len(),used as usize);
    jobs
}

pub(crate) fn style_refusals_for_product(plan:&exact_plan::Plan,tier:bool,canvas:bool)->Vec<(u32,&'static str)> {
    let v=at_views::project(plan);
    let scope=style_scope(plan,tier);
    let fields:Vec<_>=plan.types.iter().map(|t|t.fields.len).collect();
    let mut wire=vec![0;plan.code.len()*4];
    let mut stack=vec![0;plan.code.len()];
    let pan:Vec<_>=(0..plan.nodes.len()).map(|i|
        pan_conflict(plan,&v,&fields,i,canvas,&mut wire,&mut stack) as u8).collect();
    let jobs=style_jobs(plan,&v,&scope,&pan);
    let answers=stamp_answers(plan,&v,&jobs);
    let handles=invalid_handle_codes(plan);
    let mut out=vec![0;(answers.len()+plan.nodes.len())*2+handles.len()];
    let used=crate::at_bridge::at_selection_style_rows(&v.nodes,&v.bindings,&plan.code,&v.spans,&v.text,
        &scope,&pan,&answers,&jobs,&handles,tier,canvas,&mut out).unwrap();
    out[..used as usize].chunks_exact(2).map(|q|(q[0],style_label(q[1]))).collect()
}

fn style_label(id:u32)->&'static str {
    static LABELS:[std::sync::OnceLock<String>;259]=[const {std::sync::OnceLock::new()};259];
    let mut slot=[u32::MAX];
    let mut raw=[0;128];
    let n=crate::at_bridge::at_selection_style_label(id,&mut slot,&mut raw).unwrap();
    assert!(n>0);
    let bytes=&raw[..n as usize];
    let label=LABELS[slot[0] as usize].get_or_init(||String::from_utf8(bytes.to_vec()).unwrap());
    assert_eq!(label.as_bytes(),bytes);
    label
}
