type LbFrameReply=[u32;25];
fn lb_fw(x:U)->u32{x.raw() as u32}
fn lb_run(f:&crate::MeasuredBlockFrame)->[u32;5]{
    [f.intrinsics.min_content,f.intrinsics.max_content,f.float_run[0],f.float_run[1],f.float_run_peak].map(lb_fw)
}
fn lb_clear_input(f:&crate::MeasuredBlockFrame,c:ClearSide,dir:Direction)->Vec<u8>{
    let mut h=[0;8];
    h[1..6].copy_from_slice(&lb_run(f));
    h[6]=c as u32;
    h[7]=dir as u32;
    h.map(u32::to_le_bytes).as_flattened().to_vec()
}
fn lb_frame_args(op:u32,f:Option<&crate::MeasuredBlockFrame>,ctx:&StepContext<'_>,key:NodeKey,
                 sp:&ConstraintSpace,v:MinMaxSizes,question:u32,budget:Option<&Budget>)->Vec<u8>{
    let mut h=[0;32];
    h[0]=op;
    if let Some(frame)=f {h[1..6].copy_from_slice(&lb_run(frame));}
    let parent=ctx.tree.style(ctx.node).writing;
    let s=ctx.tree.style(key);
    let c=s.columns.as_deref();
    h[6..17].copy_from_slice(&[s.clear as u32,parent.direction as u32,s.float as u32,parent.mode as u32,
        s.leaf_sizing.is_replaced() as u32,0,s.display as u32,s.position as u32,s.align_content as u32,
        c.and_then(|x|x.count).is_some() as u32,c.and_then(|x|x.width).is_some() as u32]);
    h[17..23].copy_from_slice(&[question,sp.new_formatting_context as u32,sp.fragmentainer.is_some() as u32,
        sp.incoming_break.is_some() as u32,sp.writing.mode as u32,c.is_some() as u32]);
    if let Some(b)=budget {
        h[23]=u32::MAX;
        h[24]=u32::MAX;
        h[25]=b.remaining;
        h[26]=b.spent;
    }
    h[27]=sp.bfc_offset.is_some() as u32;
    h[28]=lb_fw(sp.bfc_offset.unwrap_or_default().y);
    h[29]=lb_fw(sp.margin_strut.positive);
    h[30]=lb_fw(sp.margin_strut.negative);
    h[31]=sp.fragmentainer.map_or(0,|x|x.break_rules.0);
    let mut data=h.map(u32::to_le_bytes).as_flattened().to_vec();
    let m=Metrics::default();
    data.extend(lb_base(0,lb_fw(v.min_content),lb_fw(v.max_content),f.map_or(&m,|x|&x.metrics)));
    data.extend(lb_metric_input(s,sp,ctx.tree.calc_table()));
    data
}
fn lb_child_input(op:u32,f:&crate::MeasuredBlockFrame,ctx:&StepContext<'_>,key:NodeKey,v:MinMaxSizes)->Vec<u8>{
    lb_frame_args(op,Some(f),ctx,key,&f.space,v,0,None)
}
fn lb_empty_input(kind:&QuestionKind,ctx:&StepContext<'_>,b:&Budget)->Vec<u8>{
    let fallback=ConstraintSpace::default();
    let (q,sp)=match kind{
        QuestionKind::Layout(sp)=>(0,sp),QuestionKind::Measure(sp)=>(1,sp),QuestionKind::Intrinsic(_)=>(2,&fallback)
    };
    lb_frame_args(4,None,ctx,ctx.node,sp,MinMaxSizes::default(),q,Some(b))
}
