// Limit which callbacks a product can link. The runtime K reply
// selects the installed callbacks, including when the product is reduced.
fn raw_frame<const TEXT:bool,const PLACES:bool>(kind:&QuestionKind,v:&FrameReply)->BlockFrame{
    let mut flow=MeasuredBlockFrame::new(kind);
    if v[1]!=0{assert!(TEXT);flow.inline=Some(inline::paragraph)}
    if v[2]!=0{assert!(PLACES);flow.follows=Some(MeasuredBlockFrame::inline_follows)}
    BlockFrame{flow,text_checkpoint:None}
}
fn factory<const TEXT:bool,const PLACES:bool>(id:u32,kind:&QuestionKind)->Result<Box<dyn SolverFrame>,LayoutRefusal>{
    let d=frame_call(&[2,id]);
    match d[0]{
        1=>Ok(Box::new(raw_frame::<TEXT,PLACES>(kind,&d))),
        2=>{
            let mut f=MeasuredBlockFrame::new(kind);
            if d[3]!=0{f.justify=Some(&flow::ALIGNMENT)}
            f.export_all_oof=d[4]!=0;
            Ok(Box::new(f))
        }
        _=>unreachable!()
    }
}
pub fn block_factory(_:NodeKey,k:&QuestionKind)->Result<Box<dyn SolverFrame>,LayoutRefusal>{factory::<true,true>(1,k)}
pub fn register_block(registry:&mut SolverRegistry){
    match fr(&[2,0]){1=>registry.block=block_factory,_=>unreachable!()}
}
pub fn block_factory_without_places(_:NodeKey,k:&QuestionKind)->Result<Box<dyn SolverFrame>,LayoutRefusal>{factory::<true,false>(2,k)}
fn saved_factory(tag:u32,k:&QuestionKind)->Result<Box<dyn SolverFrame>,LayoutRefusal>{
    match resume::reuse(&[9,tag,resume::kind(k)])[0]{1=>factory::<false,false>(4,k),2=>factory::<false,false>(3,k),_=>unreachable!()}
}
pub fn block_factory_without_inline(_:NodeKey,k:&QuestionKind)->Result<Box<dyn SolverFrame>,LayoutRefusal>{saved_factory(2,k)}
pub fn block_factory_with_measured_leaves(_:NodeKey,k:&QuestionKind)->Result<Box<dyn SolverFrame>,LayoutRefusal>{saved_factory(1,k)}
pub fn block_factory_with_measured_leaves_and_alignment(_:NodeKey,k:&QuestionKind)->Result<Box<dyn SolverFrame>,LayoutRefusal>{factory::<false,false>(5,k)}
pub fn block_factory_with_measured_leaves_and_alignment_exporting_oof(_:NodeKey,k:&QuestionKind)->Result<Box<dyn SolverFrame>,LayoutRefusal>{factory::<false,false>(6,k)}
