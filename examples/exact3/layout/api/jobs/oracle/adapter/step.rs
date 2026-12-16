// Body of JobState::step_frame. The opaque solver runs only inside
// the call issued by the shared owner.
let w=self.current.as_mut().unwrap();
let mut h=[0u64;18];
h[0]=w.stack.issued;
h[2]=self.session;
h[3]=self.generation;
h[4]=self.serial;
encode_answer(&mut h[12..17],w.answer,w.answer_proof);
let (mut row,mut state)=w.stack.read(false);
let live=w.stack.payload[row[2] as usize-1].as_ref().unwrap();
row[7]=live.provisional.is_some() as u64;
row[8]=live.provisional.map_or(0,|r|r.0);
row[9]=live.shaping.len() as u64;
let token=row[2];
assert!(jobs_k::ffi::la_jobs_begin_call(&mut h,&row,w.resuming.get_mut().is_some(),w.record_observations,budget.remaining).unwrap(),"frame loan rejected");
w.stack.issued=h[0];
let ticket=h[1];
let frame=w.stack.payload[h[17] as usize-1].as_mut().unwrap();
let key=(h[8]!=2).then_some((SpaceId(h[9] as u32),Epoch(h[10])));
let mut ctx=StepContext{
    prior:(h[6]!=0).then_some(ChildAnswers{serial:h[11],caches:&self.caches}),
    tree,arena:&self.arena,node:NodeKey{index:h[7] as u32,generation:(h[7]>>32) as u32},key,
    child:decode_answer(&h[12..17],w.answer),
    child_proof:match h[14] {0=>None,1=>Some(HeightProof::Definite),2=>Some(HeightProof::Measured),3=>Some(HeightProof::Unproved),_=>unreachable!()},
    provisional:frame.provisional,shaping:&frame.shaping,inline_cache:Some(&self.inline_cache),
};
let fixture=if std::env::var_os("LA_JOBS_FIXTURES").is_some() {
    fixture_step(frame.solver.jobs_provider(),&mut state,&ctx,h[8] as u32)
} else {None};
let named=fixture.is_some();
let next=fixture.unwrap_or_else(||frame.solver.step(&mut ctx,budget));
if named {w.stack.resume(token,&state);}
let (tag,answer,solver,kind)=match &next {
    FrameStep::Continue=>(0,0,0,0),
    FrameStep::Ask(q)=>(1,0,q.solver as u32,question_tag(&q.kind)),
    FrameStep::Shape(_)=>(2,0,0,0),
    FrameStep::Finish(FrameAnswer::Layout(_))=>(3,1,0,0),
    FrameStep::Finish(FrameAnswer::Intrinsic(_))=>(3,2,0,0),
    FrameStep::Refuse(_)=>(4,3,0,0),
};
let mut b=[budget.remaining,budget.spent];
let action=jobs_k::ffi::la_jobs_end_call(&mut h,ticket,token,tag,answer,solver,kind,&mut b).unwrap();
[budget.remaining,budget.spent]=b;
match (action,next) {
    (1,FrameStep::Continue)=>FrameStep::Continue,
    (2,FrameStep::Ask(q))=>FrameStep::Ask(q),
    (3,FrameStep::Shape(inputs))=>FrameStep::Shape(inputs),
    (4,FrameStep::Finish(answer))=>FrameStep::Finish(answer),
    (5,FrameStep::Refuse(error))=>FrameStep::Refuse(error),
    (0,FrameStep::Finish(_))=>panic!("solver answered a different question"),
    _=>panic!("invalid frame reply"),
}
