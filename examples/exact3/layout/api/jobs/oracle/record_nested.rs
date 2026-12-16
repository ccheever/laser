if matches!(provider,"frame_stack::Parent"|"frame_stack::Child") {
    let pack=|n:NodeKey| u64::from(n.index)|(u64::from(n.generation)<<32);
    let kind=match frame.input { CacheInput::Box(k,..)=>k as u64,CacheInput::Intrinsic(_)=>2 };
    let parent=provider=="frame_stack::Parent";
    let input=if parent {pack(tree.children(ctx.node)[0])} else {tree.text(ctx.node).len() as u64};
    let (child,fragment)=match ctx.child {
        None=>(0,0),Some(Ok(FrameAnswer::Intrinsic(_)))=>(2,0),
        Some(Ok(FrameAnswer::Layout(id)))=>(1,id.0 as u64),_=>unreachable!()
    };
    let mut fields=vec![pack(ctx.node),kind,input,child,fragment,ctx.child_proof.map_or(0,|p|p as u64+1)];
    match &next {
        FrameStep::Ask(q)=>{
            let which=match q.kind {QuestionKind::Layout(_)=>0,QuestionKind::Measure(_)=>1,QuestionKind::Intrinsic(_)=>2};
            fields.extend_from_slice(&[1,pack(q.node),which,q.solver as u64]);
        },
        FrameStep::Finish(FrameAnswer::Layout(id))=>{
            let f=ctx.arena.get(*id);
            if parent {
                fields.extend_from_slice(&[2,f.children.get(0).unwrap().fragment.0 as u64,f.proof as u64+1]);
            } else {
                fields.extend_from_slice(&[4,f.size.width.raw() as u32 as u64,f.size.height.raw() as u32 as u64,
                    f.provisional.map_or(0,|r|r.0),f.proof as u64+1]);
            }
        },
        FrameStep::Finish(FrameAnswer::Intrinsic(s))=>{
            fields.extend_from_slice(&[3,s.min_content.raw() as u32 as u64,s.max_content.raw() as u32 as u64]);
        },
        _=>unreachable!(),
    }
    crate::jobs_trace("nested",&fields);
}
