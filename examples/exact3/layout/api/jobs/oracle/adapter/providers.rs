// A separate run of the unchanged integration tests registers their
// named K solvers. The normal suites retain the original Rust solvers.
fn fixture_step(name:&str, state:&mut [u64], c:&StepContext<'_>, kind:u32)->Option<FrameStep> {
    let node=u64::from(c.node.index)|(u64::from(c.node.generation)<<32);
    let inverted=name.starts_with("jobs::") && name.ends_with("::Inverted");
    if name=="jobs::TextFrame" || inverted {
        let text=c.tree.text(c.node);
        let px=c.tree.calc_table().get(CalcId(0)).px;
        let mut step=|status,values:&[f32]|jobs_k::ffi::la_jobs_text_frame(
            state,node,text.len() as u64,inverted,status,values,px).unwrap();
        let action=match c.shaping {
            []=>step(0,&[]),
            [Ok(run)]=>{
                let mut chunks=run.glyphs.chunks(1024).peekable();
                let mut values=Vec::with_capacity(1024);
                while let Some(chunk)=chunks.next() {
                    values.clear();
                    values.extend(chunk.iter().map(|g|g.advance));
                    if chunks.peek().is_none(){break}
                    assert_eq!(step(4,&values),1,"invalid text continuation");
                }
                step(1,&values)
            },
            [Err(e)]=>{
                if inverted {assert_eq!(*e,ShapeFailure::InvalidReply);}
                step(2,&[])
            },
            _=>panic!("unexpected text batch"),
        };
        return Some(match action {
            1=>FrameStep::Continue,
            3=>FrameStep::Shape(vec![(NodeKey{index:state[1] as u32,generation:(state[1]>>32) as u32},
                ShapeInput{paragraph:text.into(),target:state[2] as usize..state[3] as usize,
                context:0..state[4] as usize,font:FontId(state[5] as u32),features:FeatureSetId(0),
                level:BidiLevel(0),script:Script(0),lang:Lang(0),metric_revision:state[6]})]),
            4=>FrameStep::Finish(FrameAnswer::Layout(c.arena.insert(Fragment{
                node:c.node,key:c.key.unwrap(),
                size:LayoutSize{width:LayoutUnit::from_raw(state[7] as i32),height:LayoutUnit::from_raw(state[8] as i32)},
                proof:match state[10] {2=>HeightProof::Measured,_=>unreachable!()},
                provisional:(state[9]!=0).then_some(EstimateRevision(state[9])),
                ..Default::default()
            }))),
            _=>panic!("invalid text continuation"),
        })
    }
    if matches!(name,"frame_stack::Parent"|"frame_stack::Child") {
        let input=if name=="frame_stack::Parent" {
            let leaf=c.tree.children(c.node)[0];
            u64::from(leaf.index)|(u64::from(leaf.generation)<<32)
        } else {c.tree.text(c.node).len() as u64};
        let mut answer=[0;5];
        encode_answer(&mut answer,c.child,c.child_proof);
        let action=jobs_k::ffi::la_jobs_nested(state,node,kind,input,answer[0] as u32,
            answer[1] as u32,answer[2] as u32).unwrap();
        let width=LayoutUnit::from_raw(state[7] as i32);
        let height=LayoutUnit::from_raw(state[8] as i32);
        return Some(match action {
            1=>{
                let leaf=NodeKey{index:state[1] as u32,generation:(state[1]>>32) as u32};
                let kind=match state[2] {
                    0=>QuestionKind::Layout(Default::default()),
                    1=>QuestionKind::Measure(Default::default()),
                    2=>QuestionKind::Intrinsic(IntrinsicInput{epoch:c.tree.epoch(leaf),..Default::default()}),
                    _=>unreachable!()
                };
                FrameStep::Ask(Question{node:leaf,solver:match state[3] {1=>Solver::Flex,_=>unreachable!()},kind})
            }
            2|4=>{
                let mut f=Fragment{node:c.node,key:c.key.unwrap(),size:LayoutSize{width,height},
                    proof:match state[6] {2=>HeightProof::Measured,_=>unreachable!()},
                    provisional:(state[9]!=0).then_some(EstimateRevision(state[9])),..Default::default()};
                if action==2 {
                    let id=FragmentId(state[5] as u32);
                    f.size=c.arena.get(id).size;
                    f.children=vec![PlacedChild{fragment:id,offset:LayoutPoint::default()}].into();
                }
                FrameStep::Finish(FrameAnswer::Layout(c.arena.insert(f)))
            },
            3=>FrameStep::Finish(FrameAnswer::Intrinsic(MinMaxSizes{min_content:width,max_content:height})),
            _=>panic!("invalid nested continuation"),
        })
    }
    None
}
