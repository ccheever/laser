// Only in the scratch input collector. The continuation below has
// already returned the original answer, so tracing cannot feed it.
let provider=frame.solver.jobs_provider();
let inverted=provider.starts_with("jobs::") && provider.ends_with("::Inverted");
if provider=="jobs::TextFrame" || inverted {
    let node=u64::from(ctx.node.index)|(u64::from(ctx.node.generation)<<32);
    let mut fields=vec![node,tree.text(ctx.node).len() as u64,inverted as u64,
                       tree.calc_table().get(CalcId(0)).px.to_bits()];
    match &next {
        FrameStep::Continue=>fields.push(1),
        FrameStep::Shape(batch)=>{
            let (k,input)=&batch[0];
            assert_eq!(*k,ctx.node);
            fields.extend_from_slice(&[3,input.target.start as u64,input.target.end as u64,
                input.context.end as u64,input.font.0 as u64,input.metric_revision]);
        }
        FrameStep::Finish(FrameAnswer::Layout(id))=>{
            let f=ctx.arena.get(*id);
            fields.extend_from_slice(&[4,f.size.width.raw() as u32 as u64,f.size.height.raw() as u32 as u64,
                f.provisional.map_or(0,|r|r.0),f.proof as u64+1]);
            match &ctx.shaping[0] {
                Ok(run)=>{
                    fields.push(1);
                    fields.extend(run.glyphs.iter().map(|g|g.advance.to_bits() as u64));
                },
                Err(_)=>fields.push(2),
            }
        },
        _=>unreachable!(),
    }
    crate::jobs_trace("text",&fields);
}
