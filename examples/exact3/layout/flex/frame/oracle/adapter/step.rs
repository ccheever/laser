let parent=ctx.tree.style(ctx.node);
let mut q=f_run(7,&f_d(&[self.owner.state,budget.remaining,0]));
if q[2]!=0{budget.charge(1);}
if q[0]==0{return FrameStep::Continue;}
if q[0]==1{
    if let Some(early)=self.init_state(ctx,parent){return early;}
    q=f_run(7,&f_d(&[self.owner.state,budget.remaining,1]));
}
match (q[0],&mut self.state){
    (2,State::Layout(layout))=>layout.step(ctx,parent,budget,q[1]),
    (3,State::Intrinsic(frame))=>Self::step_intrinsic(frame,ctx,budget,q[1]),
    _=>unreachable!()
}
