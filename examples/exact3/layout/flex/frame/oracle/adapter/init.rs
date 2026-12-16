let mut q = [0; 6];
let init = |scan, output: &mut [u32]| {
    flex_k::fx_solver_init(&self.owner, parent.display as u32,
        parent.is_scroll_container() as u32, parent.align_items as u32, scan, output).unwrap()
};
init(2, &mut q);
if q[0] == 4 {
    init(Self::check_nested_scroll_break(ctx.tree, ctx.node) as u32, &mut q);
}
if q[0]==0{return None;}
if q[0]==1{return Some(FrameStep::Refuse(LayoutRefusal::UnsupportedFragmentation(
    "forced breaks inside nested baseline-aligned scrolling rows"
)));}
let children=match f_children(&self.owner.frame,ctx.node){
    Ok(walk)=>walk,Err(e)=>return Some(FrameStep::Refuse(e))
};
let State::Initial(kind,scratch)=&mut self.state else{unreachable!()};
match (q[0],kind){
    (2,QuestionKind::Layout(space)|QuestionKind::Measure(space))=>{
        let scratch=if q[1]!=0{core::mem::take(scratch)}else{unreachable!()};
        let resume=if q[2]!=0 && flex_k::fx_f_take_resume(&mut self.owner.frame).unwrap()!=0{Some(self.resume.take().unwrap())}else{None};
        match layout::Layout::new_with_scratch(ctx.node,parent,*space,ctx,self.owner.frame.enable_fast!=0,resume,children,scratch){
            Ok(layout)=>self.state=State::Layout(layout),Err(err)=>return Some(err.into())
        }
    }
    (3,QuestionKind::Intrinsic(input))=>{
        match intrinsic::Intrinsic::new(ctx.node,*input,ctx,children){
            Ok(frame)=>self.state=State::Intrinsic(Box::new(frame)),Err(err)=>return Some(err.into())
        }
    }
    _=>unreachable!()
}
assert!(flex_k::fx_solver_ready(&mut self.owner, &q).unwrap());
None
