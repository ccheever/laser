#[test]
fn flow_alignment_matrix() {
    use AlignSelf::*;
    use GridAlignment as G;
    use WritingMode::*;
    let mut set=Vec::new();
    for a in [Auto,Normal,Stretch,Start,End,FlexStart,FlexEnd,Center,Baseline,LastBaseline] {
        set.extend([G::Standard(a),G::Safe(a)]);
    }
    for safe in [false,true] {
        set.extend([G::SelfStart{safe},G::SelfEnd{safe},G::Left{safe},G::Right{safe}]);
    }
    let modes=[HorizontalTb,VerticalRl,VerticalLr,SidewaysRl,SidewaysLr];
    let dirs=[Direction::Ltr,Direction::Rtl];
    let mut seed=732391u32;
    let mut random=|n:usize|{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed as usize % n};
    let mut c=BoxStyle::default();
    let mut p=BoxStyle::default();
    for &a in &set {
        for own in [true,false] {
            for mode in modes {
                for direction in dirs {
                    c.writing=Writing{mode:modes[random(5)],direction:dirs[random(2)]};
                    p.writing=Writing{mode,direction};
                    c.grid_item.justify_self=if own {a}else{G::Standard(Auto)};
                    c.grid_item.align_self=set[random(set.len())];
                    p.grid_container.justify_items=if own {G::Standard(Auto)}else{a};
                    c.float=FloatSide::None;
                    c.position=Position::Static;
                    let j=(ALIGNMENT.block)(&c,&p);
                    let mut text=TextStyle::default();
                    text.text_align=[TextAlign::Start,TextAlign::Right][random(2)];
                    let _=aligned(&c,&text,j);
                    let _=requests_alignment(&c,&p);
                    c.position=Position::Absolute;
                    let _=requests_alignment(&c,&p);
                    let _=(ALIGNMENT.block)(&c,&p);
                    let _=(ALIGNMENT.positioned)(&c,&p,U::from_raw(781)).unwrap();
                    c.position=Position::Static;
                    c.float=FloatSide::Right;
                    let _=(ALIGNMENT.block)(&c,&p);
                }
            }
        }
    }
    c.grid_item.align_self=G::Standard(Stretch);
    let _=aligned(&c,&TextStyle::default(),None);
    for a in [Justify::Start,Justify::Center,Justify::End] {
        for safe in [false,true] {
            for n in [i32::MIN,-17,-1,0,1,17,i32::MAX] {
                for v in [i32::MIN,-3,0,3,i32::MAX] {
                    let _=(ALIGNMENT.offset)((a,safe),U::from_raw(v),U::from_raw(n));
                }
            }
        }
    }
}

#[test]
fn flow_turn_boundaries() {
    let mut seed=21364377u32;
    let mut draw=|n:usize|{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);(seed>>8) as usize%n};
    let modes=[WritingMode::HorizontalTb,WritingMode::VerticalRl,WritingMode::VerticalLr,WritingMode::SidewaysRl,WritingMode::SidewaysLr];
    let u=U::from_raw;
    let units=[U::MIN,u(-19),u(-1),Z,u(1),u(10),u(11),u(12),u(51),U::MAX];
    for i in 0..1200 {
        let mut tree=SimpleTree::default();
        let arena=FragmentArena::default();
        let mut p=BoxStyle{display:Display::Block,..Default::default()};
        p.writing.mode=modes[draw(5)];
        p.writing.direction=[Direction::Ltr,Direction::Rtl][draw(2)];
        p.grid_container.justify_items=GridAlignment::Standard(AlignSelf::Stretch);
        let root=tree.insert(None,p.clone());
        let mut style=p.clone();
        if draw(3)==0 {style.writing.mode=modes[draw(5)];}
        style.position=Position::Relative;
        style.inset[0]=LengthValue::Px(if i%13==0{f32::NAN}else{-1.5});
        style.inset[3]=LengthValue::Percent(0.5);
        if draw(4)==0 {style.min_size[0]=LengthValue::Keyword(SizeKeyword::MinContent);}
        if draw(4)==0 {style.max_size[0]=LengthValue::Keyword(SizeKeyword::MaxContent);}
        if draw(4)==0 {style.grid_item.justify_self=GridAlignment::Safe(AlignSelf::Center);}
        style.margin=[LengthValue::Px(0.);4];
        if draw(2)==0 {style.margin[draw(4)]=LengthValue::Auto;}
        style.float=[FloatSide::None,FloatSide::None,FloatSide::None,FloatSide::None,FloatSide::InlineEnd,FloatSide::InlineStart][draw(6)];
        style.clear=[ClearSide::Left,ClearSide::Both,ClearSide::Right,ClearSide::None][draw(4)];
        let node=tree.insert(Some(root),style);
        if draw(3)==0 {tree.insert(Some(node),p.clone());}
        let mut sp=ConstraintSpace::default();
        sp.writing=p.writing;
        sp.available[0]=Available::Definite(u(11));
        sp.bfc_offset=Some(point(units[draw(10)],units[draw(10)]));
        if draw(2)==0 {sp.clearance_floor=Some(units[draw(10)]);}
        let key=arena.intern_space(&sp,&SubtreeDeps::default());
        let rect=ExclusionRect{side:FloatSide::Right,rect:LayoutRect{x:u(5),y:u(-1),width:u(12),height:u(11)}};
        let out=if draw(3)==0 {arena.intern_exclusions(ExclusionSpace{rects:vec![rect].into()})}else{None};
        let frag=Fragment{node,key:(key,Epoch(1)),size:LayoutSize{width:units[draw(10)],height:units[draw(10)]},
            self_collapsing:draw(2)==0,bfc_block_offset:Some(units[draw(10)]),exclusions_out:out,
            end_margin_strut:MarginStrut{positive:u(3),negative:u(-1)},..Default::default()};
        let id=arena.insert(frag);
        let mut ctx=StepContext{prior:None,tree:&tree,arena:&arena,node:root,key:Some((key,Epoch(1))),
            child:None,child_proof:None,provisional:None,shaping:&[],inline_cache:None};
        let mut f=MeasuredBlockFrame::new(&QuestionKind::Layout(sp));
        f.phase=Phase::Flow;
        f.metrics.size[0]=Some(units[draw(10)]);
        f.metrics.edges[0]=u(11);
        f.metrics.start.x=units[draw(10)];
        f.justify=Some(&ALIGNMENT);
        if i%5==0 {f.omitted=Some(BlockRule::AlignedBlockMargins);}
        f.cursor=LayoutSum::from_raw([i64::MIN,-11,0,5,10,i64::MAX][draw(6)]);
        f.adjoins=draw(2)==0;
        f.pending=MarginStrut{positive:u(11),negative:u(-10)};
        if draw(2)==0 {
            let ex=f.extras();
            ex.rects=vec![rect;[1,15,16,17,32,33][draw(6)]];
            ex.clear_bottom=[Some(units[draw(10)]),Some(units[draw(10)])];
            ex.float_top=Some(units[draw(10)]);
        }
        let Ok(mut child)=Child::new(&f,&ctx,node) else {continue};
        for _ in 0..24 {
            if matches!(child.stage,Stage::Receive|Stage::Intrinsic) {
                ctx.child=Some(Ok(FrameAnswer::Layout(id)));
            } else {ctx.child=None;}
            let step=child.step(&mut f,&ctx);
            if matches!(step,FrameStep::Refuse(_)) || matches!(f.phase,Phase::Children){break;}
        }
    }
}

// Force the two invariants that terminate a debug transition. Read
// the mutated state even on unwinding, including the last attempt.
#[test]
fn flow_invariant_failures() {
    for missing in [false,true] {
        let mut tree=SimpleTree::default();
        let p=BoxStyle{display:Display::Block,..Default::default()};
        let root=tree.insert(None,p.clone());
        let node=tree.insert(Some(root),p.clone());
        tree.insert(Some(node),p.clone());
        let arena=FragmentArena::default();
        let sp=ConstraintSpace::default();
        let key=arena.intern_space(&sp,&SubtreeDeps::default());
        let id=arena.insert(Fragment{node,key:(key,Epoch(1)),..Default::default()});
        let ctx=StepContext{prior:None,tree:&tree,arena:&arena,node:root,key:Some((key,Epoch(1))),
            child:Some(Ok(FrameAnswer::Layout(id))),child_proof:None,provisional:None,shaping:&[],inline_cache:None};
        let mut f=MeasuredBlockFrame::new(&QuestionKind::Layout(sp));
        f.phase=Phase::Flow;
        f.extras().rects.push(ExclusionRect{side:FloatSide::Left,rect:LayoutRect::default()});
        let mut c=Child::new(&f,&ctx,node).unwrap();
        c.bfc=false;
        c.stage=Stage::Receive;
        c.adjoins=false;
        if missing {c.assumed=Some((Z,None,false));} else {c.attempts=4;}
        let mut t=Turn::start(&c,&f,&p,&p);
        arena.with(id,|g|t.fragment(g.size,g.bfc_block_offset,g.exclusions_out,g.self_collapsing,g.proof,g.end_margin_strut));
        if !missing {t.empty(&ctx,node);}
        let result=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||c.step(&mut f,&ctx)));
        let error=result.err().expect("must stop");
        let msg=error.downcast_ref::<&str>().copied().or_else(||error.downcast_ref::<String>().map(String::as_str)).unwrap();
        let mut after=t;
        after.child(&c);
        after.frame(&f);
        after.ask_empty=!missing;
        after.action=match msg {
            "float layout did not converge"=>5,
            "resolved float placement"=>6,
            _=>panic!("unexpected {msg}"),
        };
        record_packet(&t.pack(),&after.pack());
    }
}

#[test]
fn flow_relative_boundaries() {
    let mut calc=CalcTable::default();
    let id=calc.insert(CalcExpression{px:1.5,fraction:0.5,percent:"12.25".parse().unwrap()});
    for i in 1..64 {calc.insert(CalcExpression{px:i as f64,..Default::default()});}
    for mode in [WritingMode::HorizontalTb,WritingMode::VerticalRl,WritingMode::VerticalLr,WritingMode::SidewaysLr,WritingMode::SidewaysRl] {
        for direction in [Direction::Ltr,Direction::Rtl]{
            let writing=Writing{mode,direction};
            for width in [None,Some(U::MIN),Some(U::MAX),Some(U::from_raw(640))] {
                let inset=[LengthValue::Percent(0.5),LengthValue::Px(3.25),LengthValue::Px(-1.5),LengthValue::Calc(id)];
                let _=relative_offset(inset,[width,Some(U::from_raw(17))],writing,&calc);
            }
        }
    }
}
