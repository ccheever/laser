#[test]
fn positioned_matrix(){
    use WritingMode::*;
    use GridAlignment as G;
    use AlignSelf as A;
    use LengthValue as L;
    use StaticAlignment::*;
    let mut seed=0x5769285du32;
    let mut pick=|n:usize|{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);(seed as usize>>10)%n};
    let u=U::from_raw;
    let values=[U::MIN,u(-1),Z,u(1),u(5),u(11),u(319),U::MAX];
    let modes=[HorizontalTb,VerticalRl,VerticalLr,SidewaysRl,SidewaysLr];
    let dirs=[Direction::Ltr,Direction::Rtl];
    let aligns=[Near,Far,Center,SafeCenterNear,SafeCenterFar,SafeFar,SafeNear,SpaceCenter,SpaceEnd,SafeSpaceCenter,SafeSpaceEnd,SafeSpaceStart];
    let mut grids=Vec::new();
    for a in [A::Auto,A::Normal,A::Stretch,A::Start,A::End,A::FlexStart,A::FlexEnd,A::Center,A::Baseline,A::LastBaseline]{grids.extend([G::Standard(a),G::Safe(a)]);}
    for safe in [true,false]{grids.extend([G::Left{safe},G::Right{safe},G::SelfStart{safe},G::SelfEnd{safe}]);}
    for i in 0..1600 {
        let mut tree=SimpleTree::default();let arena=FragmentArena::default();
        let mut p=BoxStyle{display:Display::Block,..Default::default()};
        p.position=[Position::Relative,Position::Static][pick(2)];
        p.writing=Writing{mode:modes[pick(5)],direction:dirs[pick(2)]};
        let root=tree.insert(None,p.clone());
        let mut s=p.clone();
        s.position=[Position::Absolute,Position::Fixed][pick(2)];
        s.writing=Writing{mode:modes[pick(5)],direction:dirs[pick(2)]};
        s.grid_item.justify_self=grids[pick(grids.len())];
        s.grid_item.align_self=grids[pick(grids.len())];
        if i%3==0{s.grid_item.justify_self=G::Standard(A::Stretch);s.grid_item.align_self=G::Standard(A::Stretch);}
        s.inset_credit=pick(16) as u8;
        if pick(5)==0{s.leaf_sizing=LeafSizing::Replaced{ratio_from_host:true};}
        for n in 0..4{
            s.inset[n]=[L::Auto,L::Px(0.),L::Px(1.),L::Percent(0.5),L::Px(-0.25)][pick(5)];
            s.margin[n]=[L::Auto,L::Px(-0.25),L::Px(0.),L::Px(1.)][pick(4)];
            s.padding[n]=[L::Px(0.),L::Px(1.),L::Percent(0.25)][pick(3)];
        }
        for n in 0..2{
            if pick(4)==0{s.size[n]=L::Keyword(SizeKeyword::MaxContent);}
            s.min_size[n]=[L::Auto,L::Px(0.5),L::Percent(0.5),L::Keyword(SizeKeyword::MinContent)][pick(4)];
            s.max_size[n]=[L::Auto,L::Px(3.),L::Keyword(SizeKeyword::FitContent)][pick(3)];
        }
        if i%17==0{
            s.leaf_sizing=LeafSizing::Intrinsic;s.size=[L::Auto;2];s.inset=[L::Px(1.);4];
            s.grid_item.justify_self=G::Standard(A::Stretch);s.min_size=[L::Px(0.);2];s.max_size=[L::Px(1.);2];
            let invalid=L::Px(f32::NAN);
            match i%5 {0=>s.inset[pick(4)]=invalid,1=>s.margin[pick(4)]=invalid,2=>s.padding[pick(4)]=invalid,
                3=>s.min_size[0]=invalid,_=>s.max_size[0]=invalid}
        }
        let node=tree.insert(Some(root),s.clone());
        let cb=PositioningContainer{padding_box:LayoutRect{x:values[pick(8)],y:values[pick(8)],width:values[2+pick(6)],height:values[2+pick(6)]},writing:p.writing};
        let cl=LayoutSides{top:values[pick(8)],right:values[pick(8)],bottom:values[pick(8)],left:values[pick(8)]};
        let size=LayoutSize{width:values[2+pick(6)],height:values[2+pick(6)]};
        let mut entry=OutOfFlow{node,static_position:LayoutPoint{x:values[pick(8)],y:values[pick(8)]},
            static_writing:s.writing,static_rect:Some(StaticPositionRect{size,align:[aligns[pick(12)],aligns[pick(12)]]}),
            containing_block:if i%4==0{Some(PositioningContainer{writing:s.writing,..cb})}else{None}};
        let sp=ConstraintSpace::default();
        let mut frame=super::MeasuredBlockFrame::new(&QuestionKind::Layout(sp.clone()));
        use super::BlockRule::*;
        frame.omitted=Some([SafeStartHeld,CentredSpaceInContainingBlock,StaticRectangleFromItsStart,StaticPositionInContainingBlock][pick(4)]);
        entry=frame.seeded_static_entry(entry,cb);
        let key=arena.intern_space(&sp,&SubtreeDeps::default());
        let mut ctx=StepContext{tree:&tree,prior:None,node:root,arena:&arena,child:None,key:Some((key,Epoch(2))),child_proof:None,provisional:None,shaping:&[],inline_cache:None};
        let id=arena.insert(Fragment{node:root,key:(key,Epoch(2)),size,out_of_flow:vec![entry].into(),..Default::default()});
        if p.writing.mode.is_vertical(){frame.place_positioned(&ctx,id,entry.static_position);}
        let Ok(mut b)=PositionedBox::new_with_clearance(entry,Solver::Block,cb,cl,sp.env,&tree) else{continue};
        if i%3==0{b=b.resolving_in_the_exporter();}
        for _ in 0..3 {
            match b.step(&ctx) {
                PositionedStep::Place(..)=>break,
                PositionedStep::Ask(q)=>{
                    ctx.child=Some(Ok(match q.kind{
                        QuestionKind::Intrinsic(_)=>FrameAnswer::Intrinsic(MinMaxSizes{min_content:u(5),max_content:u(77)}),
                        _=>FrameAnswer::Layout(id)
                    }));
                }
            }
        }
    }
}

#[test]
fn publication_edges(){
    use super::{BlockRule,MeasuredBlockFrame};
    let u=U::from_raw;
    for i in 0..128 {
        let mut tree=SimpleTree::default();
        let mut p=BoxStyle{display:Display::Block,position:Position::Relative,..Default::default()};
        p.absolute_clearance=LayoutSides{top:u(3),left:u(8),bottom:u(9),right:u(7)};
        p.writing.direction=Direction::Rtl;
        if i&2!=0 {p.overflow=[Overflow::Scroll;2];}
        let root=tree.insert(None,p.clone());
        let child=tree.insert(Some(root),BoxStyle{position:Position::Absolute,..p.clone()});
        let arena=FragmentArena::default();
        let sp=ConstraintSpace::default();
        let key=arena.intern_space(&sp,&SubtreeDeps::default());
        let ctx=StepContext{tree:&tree,prior:None,node:root,arena:&arena,child:None,key:Some((key,Epoch(2))),child_proof:None,provisional:None,shaping:&[],inline_cache:None};
        let mut f=MeasuredBlockFrame::new(&QuestionKind::Layout(sp));
        f.metrics.size[0]=Some(u(100));f.height=u(80);
        f.omitted=Some(BlockRule::StaticRectangleFromItsStart);
        let mut e=OutOfFlow{node:child,static_writing:p.writing,..Default::default()};
        if i&1!=0{e.containing_block=Some(PositioningContainer::default());}
        f.extras().pending_oof.push_back(e);
        let _=f.position_step(&ctx);
        f.extras().position=None;
        f.omitted=Some(BlockRule::RightToLeftOverflow);
        f.has_content=true;f.separate=false;
        f.measured=i&8!=0;
        f.cleared_end_margin=i&16!=0;
        f.pending=MarginStrut{positive:u(9),negative:u(-7)};
        f.metrics.min[1]=[Z,u(12)][(i>>2)&1];
        f.cursor=LayoutSum::from_raw([-1,11,12,13][i>>5]);
        let mut content=ScrollContent::default();
        content.include(LayoutRect{x:u(-105),y:u(-70),width:u(230),height:u(203)},LayoutPoint::default());
        f.extras().scroll_content=Some(content);
        let _=f.publish(&ctx,&mut Budget::new(500));
    }
}
