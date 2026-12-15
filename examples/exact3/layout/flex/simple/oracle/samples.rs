#[test]
fn metric_cases(){
    let mut seed=8374125u32;
    let mut pick=|n:u32|{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);(seed>>8)%n};
    let u=U::from_raw;
    let auto=LengthValue::Auto;
    let z=LengthValue::Px(0.);
    let px=LengthValue::Px(2.);
    let pc=LengthValue::Percent(0.25);
    let bad=LengthValue::Px(f32::NAN);
    for i in 0..4096{
        let mut tree=SimpleTree::default();
        let expr=tree.calc.insert(CalcExpression{px:1.,fraction:0.25,percent:Default::default()});
        let mut s=BoxStyle{display:Display::Flex,..Default::default()};
        let a=pick(2) as usize;
        if a==1{s.flex_direction=FlexDirection::Column;}
        if pick(3)==1{s.flex_wrap=FlexWrap::Wrap;}
        let mut sp=ConstraintSpace::default();
        for j in 0..2{
            if pick(2)==1{sp.percent_basis[j]=Some(u(pick(1000) as i32));}
            sp.available[j]=[Available::Definite(u(pick(640) as i32)),Available::MaxContent,Available::MinContent][pick(3) as usize];
            if pick(3)==0{sp.fixed[j]=Some((u(pick(731) as i32),Definite(pick(2)==1)));}
            sp.ignore_own_size[j]=pick(6)==0;sp.ignore_own_bounds[j]=pick(5)==0;
            s.padding[j]=[px,z,z,pc,bad,z,z,z,z][pick(9) as usize];
            s.min_size[j]=[px,auto,auto,z,bad,auto,pc,auto,auto][pick(9) as usize];
            s.max_size[j]=[px,auto,auto,auto,bad,auto,pc,auto,auto][pick(9) as usize];
            s.size[j]=[px,auto,auto,z,bad,auto,pc,auto,auto,auto,auto,auto][pick(12) as usize];
            s.gap[j]=[px,z,z,z,bad,z,pc,z,LengthValue::Calc(expr),LengthValue::Px(-2.)][pick(10) as usize];
        }
        s.border.left=u(pick(20) as i32);s.border.bottom=u(pick(22) as i32);
        let node=tree.insert(None,s.clone());
        let mut cs=BoxStyle::default();
        match pick(5){0=>cs.flex_basis=px,1=>{cs.flex_basis=px;cs.position=Position::Absolute;},2=>{cs.flex_basis=px;cs.display=Display::None;},_=>()}
        let child=tree.insert(Some(node),cs);
        let _=inline_metrics(&tree,&tree.node_info(node),&s,&sp,tree.children(node),a,(i%3==0).then_some(child),i%4);
    }
}

#[test]
fn inline_cases(){
    for k in 0..360{let _=inline_case(k,1);}
}
fn inline_case(k:usize,reps:usize)->u64{
    let mut tree=SimpleTree::default();
    let arena=FragmentArena::default();
    let px=LengthValue::Px(1.);
    let mut s=BoxStyle{display:Display::Flex,..Default::default()};
    if k%2==1{s.flex_direction=FlexDirection::Column;}
    let mut sp=ConstraintSpace::default();
    sp.available[0]=Available::Definite(U::from_raw(1024));
    let mut n=[1,2,3,4,5,7,8,9,15,16,17,32][k/2%12];
    let mode=k/24;
    match mode{
        1=>s.flex_wrap=FlexWrap::Wrap,
        2=>s.align_items=AlignItems::FlexStart,
        3=>s.position=Position::Relative,
        4=>s.aspect_ratio=Some(AspectRatio::new(1.,2.)),
        5=>sp.available[0]=Available::MinContent,
        6=>sp.available[1]=Available::MinContent,
        7=>s.gap=[px;2],
        8=>s.size=[LengthValue::Px(25.);2],
        9=>s.display=Display::Block,
        10=>n=0,
        11=>s.align_items=AlignItems::Baseline,
        12=>s.align_content=AlignContent::Stretch,
        13=>s.justify_content=JustifyContent::SpaceAround,
        _=>()
    }
    if reps>1&&mode==1{s.size[1]=LengthValue::Px(8.);}
    let p=tree.insert(None,s);
    for j in 0..n{
        let mut cs=BoxStyle{display:Display::Block,..Default::default()};
        cs.size=[LengthValue::Px((j%5+1) as f32),px];
        if mode==3||mode==4{cs.position=Position::Absolute;}
        if mode==14{cs.display=Display::None;}
        tree.insert(Some(p),cs);
    }
    let ctx=StepContext{tree:&tree,arena:&arena,node:p,prior:None,key:None,child:None,child_proof:None,provisional:None,shaping:&[],inline_cache:None};
    let mut hash=0u64;let mut built=0;
    ColdContext::fx_trial(|cold|{
        for _ in 0..reps{
            let mut budget=Budget::new(2000);
            if let Some(id)=solve_simple_flex(p,&sp,None,None,&ctx,cold,&mut budget,8,reps>1){
                built+=1;arena.with(id,|f|hash=hash.wrapping_mul(31).wrapping_add(f.size.height.raw() as u64).wrapping_add(f.children.len() as u64));
                arena.release(id);
            }
            hash=hash.wrapping_add(budget.spent as u64);
        }
        if reps==1{
            for cost in [3*n+3,3*n+4]{
                let mut budget=Budget::new(cost as u32);
                if let Some(id)=solve_simple_flex(p,&sp,None,None,&ctx,cold,&mut budget,8,true){arena.release(id);}
            }
            let mut next=Budget::new(7000);
            if let Some(prev)=solve_simple_flex(p,&sp,None,None,&ctx,cold,&mut next,8,true){
                arena.with(prev,|f|hash=hash.wrapping_mul(37).wrapping_add(f.size.width.raw() as u64).wrapping_add(f.children.len() as u64));
                cold.prev=Some(prev);
                if let Some(id)=solve_simple_flex(p,&sp,None,None,&ctx,cold,&mut next,8,true){arena.release(id);}
                cold.prev=None;arena.release(prev);
            }
            let mut budget=Budget::new(3000);
            let _=try_answer_simple_flex(&QuestionKind::Layout(sp),&ctx,cold,&mut budget);
            for d in [Display::Inline,Display::Block,Display::Grid,Display::GridLanes,Display::Flex,Display::Flex]{
                if let Some(id)=solve_child_container(p,d,&sp,None,&ctx,cold,None,&mut budget,if k%5==0{1}else{5},false){arena.release(id);}
            }
        }
    },k%3==1);
    if reps>1{assert_eq!(built,reps,"case {k}");}
    hash
}

#[test]
fn item_cases(){
    struct Host;
    impl MeasureLeaf for Host{
        fn natural_block_is_final(&self)->bool{true}
        fn measure(&self,v:[Option<U>;2])->Result<LeafMetrics,LeafFailure>{
            let mut m=LeafMetrics::fixed([v[0].unwrap_or(U::from_raw(183)),v[1].unwrap_or(U::from_raw(137))]);
            m.baseline=Some(m.size[1].min(U::from_raw(91)));
            Ok(m)
        }
    }
    let mut seed=7930591u32;
    let mut pick=|n:u32|{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);(seed>>8)%n};
    let auto=LengthValue::Auto;
    let z=LengthValue::Px(0.);
    let px=LengthValue::Px(2.);
    let pc=LengthValue::Percent(0.25);
    let bad=LengthValue::Px(f32::NAN);
    let neg=LengthValue::Px(-1.25);
    let u=U::from_raw;
    for i in 0..3072{
        let mut tree=SimpleTree::default();
        let expr=tree.calc.insert(CalcExpression{px:1.,fraction:0.25,percent:Default::default()});
        let calc=LengthValue::Calc(expr);
        let arena=FragmentArena::default();
        let a=i%2;
        let mut s=BoxStyle{display:Display::Flex,..Default::default()};
        if a==1{s.flex_direction=FlexDirection::Column;}
        if pick(3)==0{s.flex_wrap=FlexWrap::Wrap;}
        let mut sp=ConstraintSpace::default();
        sp.available[0]=Available::Definite(u(pick(1000) as i32));
        if i%7==1{sp.available[0]=Available::MaxContent;}
        if i%4<2{s.size[1]=LengthValue::Px(7.25);}
        s.align_items=[AlignItems::Stretch,AlignItems::FlexEnd,AlignItems::Baseline,AlignItems::Normal,AlignItems::Center][pick(5) as usize];
        s.align_content=[AlignContent::Stretch,AlignContent::FlexEnd,AlignContent::SpaceBetween,AlignContent::Normal,AlignContent::Center][pick(5) as usize];
        s.justify_content=[JustifyContent::FlexStart,JustifyContent::Center,JustifyContent::SpaceEvenly,JustifyContent::SpaceBetween][pick(4) as usize];
        if i%13==0{s.overflow=[Overflow::Scroll;2];}
        s.gap=[z,px];s.padding[0]=px;s.border.left=u(17);
        let node=tree.insert(None,s.clone());
        let n=if i%3==0{3}else{1};
        let mut only=None;
        for j in 0..n{
            let mut cs=BoxStyle{display:Display::Block,..Default::default()};
            cs.align_self=[AlignSelf::Auto,AlignSelf::Stretch,AlignSelf::Baseline,AlignSelf::Center][pick(4) as usize];
            if pick(2)==0{cs.box_sizing=BoxSizing::BorderBox;}else{cs.box_sizing=BoxSizing::ContentBox;}
            cs.border.left=u(pick(25) as i32);cs.border.bottom=u(pick(24) as i32);
            cs.flex_basis=[auto,auto,auto,auto,z,px,pc,calc,neg][pick(9) as usize];
            cs.flex_grow=[0.,0.,0.25,1.,1.5][pick(5) as usize];
            cs.flex_shrink=[0.,0.25,1.,1.5][pick(4) as usize];
            for k in 0..2{
                cs.min_size[k]=[auto,auto,auto,z,px,pc][pick(6) as usize];
                cs.size[k]=[auto,auto,auto,auto,z,px,pc,calc][pick(8) as usize];
                cs.max_size[k]=[auto,auto,auto,auto,auto,px,pc][pick(7) as usize];
                if pick(5)==0{cs.overflow[k]=Overflow::Hidden;}
            }
            for k in 0..4{
                cs.padding[k]=[z,z,z,z,pc,px,calc,neg][pick(8) as usize];
                cs.margin[k]=[z,z,z,z,auto,pc,px,calc,neg][pick(9) as usize];
            }
            let kind=pick(12);
            if kind==0{cs.display=Display::Inline;}
            if kind==1||kind==2{cs.display=Display::Flex;}
            if (3..6).contains(&kind){
                cs.aspect_ratio=Some(AspectRatio::new(3.,2.));cs.aspect_ratio_content_box=pick(2)==0;
            }
            if kind==7{cs.position=Position::Relative;cs.inset[3]=pc;}
            if j==0{
                match i%53{
                    0=>cs.flex_outset=Some(Box::new(FlexOutset{by:[ZERO;4],fixed:ZERO})),
                    1=>cs.size[1-a]=LengthValue::Keyword(SizeKeyword::Stretch),
                    2=>cs.padding[3]=bad,3=>cs.margin[2]=bad,4=>cs.size[a]=bad,5=>cs.flex_basis=bad,
                    6=>cs.display=Display::None,7=>cs.aspect_ratio=Some(AspectRatio::new(f32::NAN,1.)),
                    8=>cs.max_size[0]=bad,9=>cs.min_size[1]=bad,10=>cs.position=Position::Absolute,11=>cs.size[1-a]=LengthValue::Px(f32::from_bits(3)),
                    _=>()
                }
            }
            let ch=tree.insert(Some(node),cs);
            if n==1{only=Some(ch);}
            if kind==1||kind==2||kind==6{
                let mut sub=BoxStyle{display:Display::Block,..Default::default()};
                sub.size=[px,if i%5==0{pc}else{px}];
                if kind==6{sub.position=Position::Absolute;}
                tree.insert(Some(ch),sub);
            }
            if kind>=8{tree.set_measured_leaf(ch,tree.epoch(ch),Some(std::rc::Rc::new(Host))).unwrap();}
        }
        let Some(m)=inline_metrics(&tree,&tree.node_info(node),&s,&sp,tree.children(node),a,only,0) else{continue};
        let ctx=StepContext{tree:&tree,arena:&arena,node,prior:None,key:None,child:None,child_proof:None,provisional:None,shaping:&[],inline_cache:None};
        ColdContext::fx_trial(|cold|{
            let mut budget=Budget::new(4000);
            if let Some(id)=solve_simple_flex_buf::<4>(node,&sp,None,None,&ctx,cold,&mut budget,8,&m){arena.release(id);}
        },i%3!=0);
    }
}

#[test]
fn gap_and_capacity(){
    for a in 0..2{
        for n in [0,1,16384,16385]{
            let mut tree=SimpleTree::default();
            let arena=FragmentArena::default();
            let expr=tree.calc.insert(CalcExpression{px:1.,fraction:0.,percent:Default::default()});
            let mut s=BoxStyle{display:Display::Flex,..Default::default()};
            if a==1{s.flex_direction=FlexDirection::Column;}
            let node=tree.insert(None,s.clone());
            let mut sp=ConstraintSpace::default();sp.available[0]=Available::MaxContent;
            for g in [LengthValue::Percent(0.25),LengthValue::Calc(expr)]{
                s.gap[0]=g;
                let _=inline_metrics(&tree,&tree.node_info(node),&s,&sp,&[],a,None,0);
            }
            for _ in 0..n{tree.insert(Some(node),BoxStyle::default());}
            let ctx=StepContext{tree:&tree,arena:&arena,node,prior:None,key:None,child:None,child_proof:None,provisional:None,shaping:&[],inline_cache:None};
            ColdContext::fx_trial(|cold|{
                let mut budget=Budget::new(0);
                let _=solve_simple_flex(node,&sp,None,None,&ctx,cold,&mut budget,8,false);
            },false);
        }
    }
}

#[test]
fn pass_boundaries(){
    struct Host;
    impl MeasureLeaf for Host{
        fn natural_block_is_final(&self)->bool{true}
        fn measure(&self,v:[Option<U>;2])->Result<LeafMetrics,LeafFailure>{
            Ok(LeafMetrics::fixed([v[0].unwrap_or(U::from_raw(95)),U::from_raw(41)]))
        }
    }
    let u=U::from_raw;
    for k in 0..72{
        let mut tree=SimpleTree::default();
        let arena=FragmentArena::default();
        let mut s=BoxStyle{display:Display::Flex,..Default::default()};
        let a=usize::from(k<16);
        if a==1{s.flex_direction=FlexDirection::Column;}
        if k>=32{s.flex_wrap=FlexWrap::Wrap;}
        s.align_content=AlignContent::Stretch;
        let node=tree.insert(None,s);
        let mut inner=[Some(u(128)),Some(u(257))];
        let mut max=[None;2];
        let mut fit=None;
        let mut definite=[true,true];
        if k<16{
            if k%2==0{inner[0]=None;definite[0]=false;}
        }else if k<32{
            inner[0]=None;definite[0]=false;
            fit=Some(u(128+k%2));max[0]=Some(u(128));
        }else if k>=48{
            inner[1]=None;definite[1]=false;
        }
        let n=if k>=32{2}else{1};
        for j in 0..n{
            let mut cs=BoxStyle{display:Display::Block,..Default::default()};
            if k<16{
                if k%4>=2{cs.size[0]=LengthValue::Px(0.5);}
            }else{
                cs.size=[LengthValue::Px(2.),LengthValue::Px(1.)];
                if k>=48 && j==0{
                    cs.display=Display::Flex;cs.size[1]=LengthValue::Auto;
                }
                if k>=48 && j==1{cs.size[1]=LengthValue::Px(5.);}
                if k>=64{cs.size[0]=LengthValue::Px(1.);}
            }
            let ch=tree.insert(Some(node),cs);
            if k<16{tree.set_measured_leaf(ch,tree.epoch(ch),Some(std::rc::Rc::new(Host))).unwrap();}
            if k>=48 && j==0{
                let mut sub=BoxStyle{display:Display::Block,..Default::default()};
                sub.size=[LengthValue::Px(1.);2];
                tree.insert(Some(ch),sub);
            }
        }
        let m=ContainerMetrics{a,b:1-a,c_pad:[ZERO;4],c_border:Default::default(),c_edges:[ZERO;2],c_min:[ZERO;2],c_max:max,
            c_inner:inner,c_definite:definite,fit_offer:fit,col_max_content:k<8,c_gap:[ZERO;2],item_basis:inner,sole_flex:None,abs_count:0};
        let sp=ConstraintSpace::default();
        let ctx=StepContext{tree:&tree,arena:&arena,node,prior:None,key:None,child:None,child_proof:None,provisional:None,shaping:&[],inline_cache:None};
        ColdContext::fx_trial(|cold|{
            let mut budget=Budget::new(4000);
            if let Some(id)=solve_simple_flex_buf::<4>(node,&sp,None,None,&ctx,cold,&mut budget,8,&m){arena.release(id);}
        },true);
    }
}
