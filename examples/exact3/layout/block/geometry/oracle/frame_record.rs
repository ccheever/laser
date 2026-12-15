fn lb_frame_record(data:Vec<u8>,answer:LbFrameReply){
    use std::io::Write;
    let mut packet=b"LBF1".to_vec();
    packet.extend_from_slice(&(data.len() as u32).to_le_bytes());
    packet.extend_from_slice(&data);
    packet.extend_from_slice(answer.map(u32::to_le_bytes).as_flattened());
    packet.extend_from_slice(b"LBF!");
    std::io::stdout().write_all(&packet).unwrap();
}
fn lb_fd(e:UnitDiagnostic)->u32{
    match e {UnitDiagnostic::NanInput=>1,UnitDiagnostic::Saturated=>2,UnitDiagnostic::NeedsIntrinsicSize=>7,_=>panic!("{e:?}")}
}
fn lb_record_empty(data:Vec<u8>,ctx:&StepContext<'_>,b:&Budget,v:Option<Result<FrameAnswer,LayoutRefusal>>){
    let mut o=[0;25];
    o[10]=v.is_some() as u32;
    o[11]=b.remaining;
    o[12]=b.spent;
    match v{
        Some(Ok(FrameAnswer::Layout(id)))=>{
            let f=ctx.arena.get(id);
            let p=f.padding;
            let e=f.border;
            assert_eq!(f.node,ctx.node);
            assert_eq!(Some(f.key),ctx.key);
            assert_eq!(f.provisional,ctx.provisional);
            assert_eq!(f.overflow,LayoutRect{width:f.size.width,height:f.size.height,..Default::default()});
            o[13..17].copy_from_slice(&[lb_fw(f.size.width),lb_fw(f.size.height),f.proof as u32,lb_fw(f.bfc_block_offset.unwrap())]);
            o[17..25].copy_from_slice(&[p.top,p.right,p.bottom,p.left,e.top,e.right,e.bottom,e.left].map(lb_fw));
        },
        Some(Err(LayoutRefusal::InvalidLength(e)))=>o[0]=lb_fd(e),
        None=>{},
        _=>panic!("unexpected shortcut {v:?}"),
    }
    lb_frame_record(data,o)
}

#[test]
fn lb_extra_frame(){
    let mut seed=0x463a95edu32;
    let mut next=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed};
    let u=LayoutUnit::from_raw;
    let clear=[ClearSide::None,ClearSide::Both,ClearSide::Left,ClearSide::Right,ClearSide::InlineStart,ClearSide::InlineEnd];
    let floats=[FloatSide::None,FloatSide::Left,FloatSide::Right,FloatSide::InlineStart,FloatSide::InlineEnd];
    for i in 0..800 {
        let mut tree=SimpleTree::default();
        let arena=FragmentArena::default();
        let mut sp=ConstraintSpace::default();
        sp.new_formatting_context=true;
        sp.margin_strut=MarginStrut{positive:u(19),negative:u(-7)};
        if i%3==0 {sp.bfc_offset=Some(LayoutPoint{x:u(77),y:u(-300)});}
        let mut s=BoxStyle{display:Display::Block,..Default::default()};
        s.writing.direction=if i%2==0 {Direction::Rtl}else{Direction::Ltr};
        s.padding=[LengthValue::Px(0.25);4];
        s.border=LayoutSides{top:u(1),right:u(2),bottom:u(3),left:u(4)};
        if i%4==0 {s.size[1]=LengthValue::Px(12.5);}
        match i%19 {
            0=>s.display=Display::Inline,
            1=>sp.new_formatting_context=false,
            2=>sp.incoming_break=Some(BreakTokenId(0)),
            3=>sp.writing.mode=WritingMode::VerticalRl,
            4=>s.aspect_ratio=Some(AspectRatio::new(3.,2.)),
            5=>s.overflow[1]=Overflow::Hidden,
            6=>s.padding[0]=LengthValue::Px(f32::NAN),
            7=>s.columns=Some(Box::new(ColumnStyle::INITIAL)),
            8=>s.min_size[0]=LengthValue::Keyword(SizeKeyword::FitContent),
            9=>sp.fragmentainer=Some(Fragmentainer{available_block:u(770),break_rules:BreakRules::COLUMN_CONTENT}),
            _=>{}
        }
        let root=tree.insert(None,s.clone());
        if i%19==10 {tree.set_text(root,"a".into());}
        let mut child=BoxStyle{display:Display::Block,..Default::default()};
        child.float=floats[(i/3)%5];
        child.clear=clear[(i/5)%6];
        child.margin=[LengthValue::Px(1.),LengthValue::Percent(0.25),LengthValue::Px(-3.),LengthValue::Px(11.)];
        child.size[0]=LengthValue::Px(9.);
        match (i/2)%9 {
            0=>child.writing.mode=WritingMode::VerticalRl,
            1=>child.leaf_sizing=LeafSizing::Replaced{ratio_from_host:false},
            2=>child.max_size[0]=LengthValue::Keyword(SizeKeyword::MinContent),
            3=>child.margin[2]=LengthValue::Px(f32::NAN),
            4=>child.padding[3]=LengthValue::Px(f32::NAN),
            5=>child.display=Display::FlowRoot,
            6=>child.size[0]=LengthValue::Percent(0.5),
            _=>{}
        }
        if (i/2)%9==2 {
            // Intrinsic sizing bypasses both the clamp and padding resolution.
            if i%2==0 {child.min_size[0]=LengthValue::Px(9.);}
            else {child.padding[1]=LengthValue::Px(f32::NAN);}
        }
        let n=tree.insert((i%19==11).then_some(root),child);
        // Make the block percentage observable through the child's auto inline size.
        let probe=if i<6 {
            let mut ratio=BoxStyle{display:Display::Block,..Default::default()};
            ratio.size[1]=LengthValue::Percent(0.5);
            ratio.aspect_ratio=Some(AspectRatio::new(2.,1.));
            Some(tree.insert(None,ratio))
        }else{None};
        let kind=if i%3==0 {QuestionKind::Measure(sp.clone())}else{QuestionKind::Layout(sp.clone())};
        let key=arena.intern_space(&ConstraintSpace::default(),&SubtreeDeps::default());
        let ctx=StepContext{prior:None,tree:&tree,arena:&arena,node:root,key:Some((key,Epoch(22))),
            child:None,child_proof:None,provisional:Some(EstimateRevision(11)),shaping:&[],inline_cache:None};
        let mut budget=Budget::new(i as u32%3);
        if i%13==0 {budget.spent=u32::MAX;}
        let _=try_answer_empty_block(&kind,&ctx,&mut budget);
        if i==13 {
            // A fixed block offer need not prove a definite height.
            let mut offered=sp.clone();
            offered.fixed[1]=Some((u(345),Definite(false)));
            let _=try_answer_empty_block(&QuestionKind::Layout(offered),&ctx,&mut budget);
        }
        let mut f=crate::MeasuredBlockFrame::new(&kind);
        f.metrics=Metrics::column_content(u(1152));
        f.float_run=[u(next() as i32%500),u(next() as i32%350)];
        f.float_run_peak=u((next()%700) as i32);
        let v=MinMaxSizes{min_content:u(179),max_content:u(1320)};
        let _=f.record_intrinsic_child(&ctx,n,v);
        let _=f.record_intrinsic_float(&ctx,n,v);
        f.clear_float_run(clear[i%6],s.writing.direction);
        if let Some(probe)=probe {
            f.space=ConstraintSpace::default();
            f.space.percent_basis[1]=Some(u(2048));
            f.space.fragmentainer=match i%3 {
                0=>None,
                1=>Some(Fragmentainer{available_block:u(770),break_rules:BreakRules::COLUMN_CONTENT}),
                _=>Some(Fragmentainer{available_block:u(770),break_rules:BreakRules::COLUMN}),
            };
            f.metrics.size[1]=Some(u(864));
            f.metrics.definite[1]=i<3;
            let _=f.intrinsic_child_contribution(&ctx,probe,v);
        }
    }
}
