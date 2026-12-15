fn raw_frame(kind:&QuestionKind,v:&FrameReply)->BlockFrame{
    let mut flow=MeasuredBlockFrame::new(kind);
    if v[1]!=0{flow.inline=Some(inline::paragraph)}
    if v[2]!=0{flow.follows=Some(MeasuredBlockFrame::inline_follows)}
    BlockFrame{flow,text_checkpoint:None}
}
fn factory(id:u32,kind:&QuestionKind)->Result<Box<dyn SolverFrame>,LayoutRefusal>{
    let d=frame_call(&[2,id]);
    match d[0]{
        1=>Ok(Box::new(raw_frame(kind,&d))),
        2=>{
            let mut f=MeasuredBlockFrame::new(kind);
            if d[3]!=0{f.justify=Some(&flow::ALIGNMENT)}
            f.export_all_oof=d[4]!=0;
            Ok(Box::new(f))
        }
        _=>unreachable!()
    }
}
pub fn block_factory(_:NodeKey,k:&QuestionKind)->Result<Box<dyn SolverFrame>,LayoutRefusal>{factory(1,k)}
pub fn register_block(registry:&mut SolverRegistry){
    match fr(&[2,0]){1=>registry.block=block_factory,_=>unreachable!()}
}
pub fn block_factory_without_places(_:NodeKey,k:&QuestionKind)->Result<Box<dyn SolverFrame>,LayoutRefusal>{factory(2,k)}
fn saved_factory(tag:u32,k:&QuestionKind)->Result<Box<dyn SolverFrame>,LayoutRefusal>{
    match resume::reuse(&[9,tag,resume::kind(k)])[0]{1=>factory(4,k),2=>factory(3,k),_=>unreachable!()}
}
pub fn block_factory_without_inline(_:NodeKey,k:&QuestionKind)->Result<Box<dyn SolverFrame>,LayoutRefusal>{saved_factory(2,k)}
pub fn block_factory_with_measured_leaves(_:NodeKey,k:&QuestionKind)->Result<Box<dyn SolverFrame>,LayoutRefusal>{saved_factory(1,k)}
pub fn block_factory_with_measured_leaves_and_alignment(_:NodeKey,k:&QuestionKind)->Result<Box<dyn SolverFrame>,LayoutRefusal>{factory(5,k)}
pub fn block_factory_with_measured_leaves_and_alignment_exporting_oof(_:NodeKey,k:&QuestionKind)->Result<Box<dyn SolverFrame>,LayoutRefusal>{factory(6,k)}
