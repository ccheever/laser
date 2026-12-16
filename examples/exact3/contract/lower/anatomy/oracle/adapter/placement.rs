fn placement<'c>(c: &'c Component, out: &mut Vec<LowerError>) -> Option<Vec<&'c Node>> {
    let view=super::AnatomyView::new(&c.view);
    let lines: Vec<_>=view.spans.iter().map(|s|s.line).collect();
    let n=view.nodes.len();
    let mut path=vec![0;n];
    let mut errors=vec![0;2*n];
    let mut messages=vec![0;256];
    loop {
        let result=cl_ffi::cl_anatomy_placement(&view.data,&view.payload,&lines,c.name.as_bytes(),
            &mut vec![0;3*n],&mut path,&mut errors,&mut messages).unwrap();
        let count=(result>>32) as usize;
        match result as u32 {
            0=>return Some(path[..count].iter().map(|&i|view.nodes[i as usize].unwrap()).collect()),
            1=>{
                let mut at=0;
                for pair in errors[..2*count].chunks_exact(2) {
                    let end=pair[0] as usize;
                    let span=if pair[1]==u32::MAX { c.span }
                        else { view.nodes[pair[1] as usize].unwrap().span() };
                    out.push(LowerError { id:"lower-anatomy-slot-placement",
                        message:String::from_utf8(messages[at..end].to_vec()).unwrap(), span });
                    at=end;
                }
                return None;
            }
            2=>messages.resize(messages.len().checked_mul(2).unwrap(),0),
            _=>panic!("bad view"),
        }
    }
}
