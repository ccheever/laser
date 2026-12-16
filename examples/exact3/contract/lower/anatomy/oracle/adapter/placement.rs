fn placement<'c>(c: &'c Component, out: &mut Vec<LowerError>) -> Option<Vec<(&'c Node, bool)>> {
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
            0=>{
                let (text,elements)=host_tags(&view);
                let mut flags=vec![0;count];
                let used=cl_ffi::cl_anatomy_slot_hosts(&view.data,&view.payload,&text,
                    &elements,&path[..count],&mut vec![0;n],&mut vec![0;5*n],
                    &mut vec![0;n],&mut flags).unwrap();
                return Some(path[..used as usize].iter().zip(flags)
                    .map(|(&i,svg)|(view.nodes[i as usize].unwrap(),svg!=0)).collect());
            }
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
