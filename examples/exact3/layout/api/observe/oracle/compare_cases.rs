struct Probe(bool);
impl SolverFrame for Probe {
    fn step(&mut self,c:&mut StepContext<'_>,_:&mut Budget)->FrameStep {
        FrameStep::Finish(if self.0 {
            FrameAnswer::Intrinsic(MinMaxSizes::default())
        } else {
            FrameAnswer::Layout(c.arena.insert(Fragment{node:c.node,key:c.key.unwrap(),..Default::default()}))
        })
    }
}
#[test]
fn comparison_vectors() {
    for mode in 0..10 {
        let mut tree=SimpleTree::default();
        let p=tree.insert(None,BoxStyle::default());
        let n=tree.insert(Some(p),BoxStyle::default());
        let mut j=LayoutJob::new(1,1,tree,SolverRegistry::new(|_,_|unreachable!()));
        let mut tree=SimpleTree::default();
        let other=tree.insert(None,BoxStyle::default());
        let factory:SolverFactory=if mode==5 { |_,_|Err(LayoutRefusal::Busy) } else {
            |_,q|Ok(Box::new(Probe(matches!(q,QuestionKind::Intrinsic(_)))))
        };
        let mut fresh=LayoutJob::new(2,1,tree,SolverRegistry::new(factory));
        let s=j.arena().intern_space(&ConstraintSpace::default(),&SubtreeDeps::default());
        let id=j.arena().insert(Fragment{node:n,index:(mode==3) as u32,key:(s,Epoch(1)),..Default::default()});
        let mut o=ObservedNode{parent:Some(p),parent_epoch:j.tree().epoch(p),parent_run:1,run_serial:17,
            accepted:Some(id),ineligible:mode==7,..Default::default()};
        o.questions.push((Solver::Block,ObservedAnswer::Measure{space:s,fragment:id}));
        o.questions.push((Solver::Block,ObservedAnswer::Layout{space:s,fragment:id}));
        let mut a=IntrinsicAnswer{input:IntrinsicInput{epoch:Epoch(47),..Default::default()},sizes:MinMaxSizes::default()};
        if mode==4 {a.sizes.max_content=LayoutUnit::from_raw(6);}
        o.questions.push((Solver::Block,ObservedAnswer::Intrinsic(Rc::new(a))));
        if mode==8 {o.parent=None;}
        let mut data=row(Some(&o)).to_vec();
        for (_,a) in &o.questions {a.retain(j.arena());}
        j.state.caches.cache_for(&j.state.arena,n).observed=Some(Box::new(o));
        j.state.caches.cache_for(&j.state.arena,p).observed=Some(Box::new(ObservedNode{run_serial:1,..Default::default()}));
        if mode!=6 {
            j.arena().retain(id);
            j.state.accepted_roots.insert(p,(s,Solver::Block,id));
        }
        if mode!=0 {
            j.state.bookmarks.keep(&j.state.arena,n,if mode==9 {FragmentId(77)}else{id},if mode==2 {18}else{17});
        }
        let mark=j.state.bookmarks.get(&n);
        data.extend([mark.map_or(0,|m|(1<<32)|m.fragment.0 as u64),mark.map_or(0,|m|m.serial)]);
        let (fragment,serial,saved)=j.accepted_child_layout(n).unwrap();
        data.extend([fragment.0 as u64,serial,saved as u64,mode,fresh.tree().epoch(other).0]);
        let result=j.compare_observations(n,&mut fresh,other);
        if let Err(ref text)=result {
            data.push(if text.starts_with("fresh sizing refusal"){101}else{100});
            data.push(text.len() as u64);
            for bytes in text.as_bytes().chunks(8) {
                let mut chunk=[0;8];
                chunk[..bytes.len()].copy_from_slice(bytes);
                data.push(u64::from_le_bytes(chunk));
            }
        } else {data.push(result.unwrap() as u64);}
        trace(5,&data);
    }
}
