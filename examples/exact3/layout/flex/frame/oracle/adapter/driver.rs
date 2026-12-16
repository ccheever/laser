fn f_run(op:u32,d:&[u32])->[u32;6]{
    let mut q=[0;6];
    flex_k::fx_f_run(op,d,&mut q).unwrap();q
}
fn f_make(id:u32,kind:&QuestionKind)->Result<Box<dyn SolverFrame>,LayoutRefusal>{
    let owner=flex_k::fx_f_open(id,f_question(kind)).unwrap();
    let frame=FlexFrame{owner,state:State::Initial(kind.clone(),Default::default()),resume:None};
    if frame.owner.whole!=0{Ok(Box::new(Whole(frame)))}else{Ok(Box::new(frame))}
}
impl FlexFrame{
    fn f_reset(&mut self,op:u32,kind:Option<&QuestionKind>)->bool{
        let q=f_run(op,&f_d(&[self.owner.state]));
        if q[2]!=0{self.resume=None;}
        let scratch=match (q[3],&mut self.state){
            (1,State::Initial(_,s)|State::Pooled(s))=>core::mem::take(s),
            (2,State::Layout(l))=>l.take_scratch(),
            (0,_)=>layout::FlexScratch::default(),
            _=>unreachable!()
        };
        flex_k::fx_f_commit(&mut self.owner,op,kind.map(f_question).unwrap_or_default(),&q).unwrap();
        self.state=match self.owner.state{0=>State::Pooled(scratch),1=>State::Initial(kind.unwrap().clone(),scratch),_=>unreachable!()};
        q[0]!=0
    }
}

fn f_question(kind:&QuestionKind)->u32{
    match kind{QuestionKind::Layout(_)=>0,QuestionKind::Measure(_)=>1,QuestionKind::Intrinsic(_)=>2}
}

// Decode the initial cursor returned by the API. No borrowed walk or
// Rust factory pointer survives frame initialization or pooling.
fn f_children(owner: &flex_k::FxFrame, parent: NodeKey) -> Result<BoxChildren, LayoutRefusal> {
    let mut walk = [0; 5];
    if !flex_k::fx_children_open(owner.measured as u32, parent.index, parent.generation, &mut walk)
        .map_err(|_| LayoutRefusal::UnsupportedSpace)? {
        return Err(LayoutRefusal::UnsupportedSpace);
    }
    let node = NodeKey { index: walk[2], generation: walk[3] };
    match (walk[0], walk[1], walk[4]) {
        (0, 1, 0) => Ok(BoxChildren::measured(node)),
        (1, 1, u32::MAX) => Ok(BoxChildren::new(node)),
        _ => Err(LayoutRefusal::UnsupportedSpace),
    }
}
