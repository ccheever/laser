#[test]
fn frame_cases(){
    let mut seed=3483215u32;
    for k in 0..512{
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut tree=SimpleTree::default();
        let mut ancestor=BoxStyle{display:Display::Block,..Default::default()};
        if k&1==1{let mut c=ColumnStyle::INITIAL;c.width=Some(LayoutUnit::from_raw(16));ancestor.columns=Some(Box::new(c));}
        let root=tree.insert(None,ancestor);
        let mut s=BoxStyle{display:Display::Flex,align_items:AlignItems::Baseline,overflow:[Overflow::Scroll;2],..Default::default()};
        let child=s.clone();
        if k&2!=0{s.display=Display::Block;}
        if k&4!=0{s.align_items=AlignItems::Normal;}
        if k&8!=0{s.overflow=[Overflow::Visible;2];}
        let parent=tree.insert(Some(root),s);
        let node=tree.insert(Some(parent),child);
        for j in 0..(seed%7){
            let mut sub=BoxStyle{display:Display::Flex,..Default::default()};
            if k&16!=0&&j==0{sub.display=Display::None;}
            if k&32!=0&&j==0{
                let mut c=ColumnStyle::INITIAL;c.breaks[k%2]=ColumnBreak::Force;sub.columns=Some(Box::new(c));
            }
            tree.insert(Some(node),sub);
        }
        let _=FlexFrame::check_nested_scroll_break(&tree,node);
        let arena=FragmentArena::default();
        let mut ctx=StepContext{tree:&tree,arena:&arena,node,prior:None,key:None,child:None,child_proof:None,provisional:None,shaping:&[],inline_cache:None};
        let kind=match k%3{
            0=>QuestionKind::Measure(ConstraintSpace::default()),
            1=>QuestionKind::Layout(ConstraintSpace::default()),
            _=>QuestionKind::Intrinsic(IntrinsicInput{epoch:tree.epoch(node),..Default::default()})
        };
        let mut reg=SolverRegistry::new(flex_factory);register_flex(&mut reg);
        for factory in [flex_factory,measured_flex_factory,row_factory,measured_row_factory,general_flex_factory]{
            let mut frame=factory(node,&kind).unwrap();
            let _=frame.allows_cold_inline_dispatch();
            let _=frame.recycle(node,&kind);
            let _=frame.prepare_for_pool();let _=frame.prepare_for_pool();
            let _=frame.recycle(node,&kind);
        }
        let mut frame=FlexFrame::new(&kind,k%2==0,BoxChildren::new);
        let _=frame.step(&mut ctx,&mut Budget::new(0));
        let _=frame.step(&mut ctx,&mut Budget::new(1));
        if let State::Intrinsic(f)=&mut frame.state{
            let _=FlexFrame::step_intrinsic(f,&ctx,&mut Budget::new(3),0);
        }
        if k&64==0{frame.prepare_for_pool();}
        frame.recycle(node,&kind);
        frame.prepare_for_pool();
        let _=frame.init_state(&ctx,tree.style(node));
    }
}
