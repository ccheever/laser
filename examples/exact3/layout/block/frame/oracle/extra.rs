#[test]
fn frame_services_and_poll_edges(){
    for i in 0..7{
        let measured=i>=4;
        let kind=QuestionKind::Layout(ConstraintSpace::default());
        let mut registry=SolverRegistry::new(block_factory);
        register_block(&mut registry);
        let factory=match i{
            0|1=>registry.block,
            2=>block_factory_without_places,3=>block_factory_without_inline,
            4=>block_factory_with_measured_leaves,5=>block_factory_with_measured_leaves_and_alignment,
            _=>block_factory_with_measured_leaves_and_alignment_exporting_oof
        };
        let frame=factory(NodeKey::default(),&kind).unwrap();
        assert_eq!(core::mem::size_of_val(&*frame),if measured{core::mem::size_of::<MeasuredBlockFrame>()}else{core::mem::size_of::<BlockFrame>()});
        if i==0{ftrace(&[2,i],&[1])}else{ftrace(&[2,i],&[if measured{2}else{1},(i<=2) as u32,(i==1) as u32,(i>=5) as u32,(i==6) as u32])}
    }
    for kind in [QuestionKind::Layout(ConstraintSpace::default()),QuestionKind::Measure(ConstraintSpace::default())]{
        let mut f=MeasuredBlockFrame::new(&kind);
        for n in [0,1,2,4,15,19,31,32,33,34,47,63]{
            let rule=BlockRule::InlineStaticPosition;
            ftrace(&[4,n,rule_code(rule)],&[(n!=rule_code(rule)) as u32,(n>=32) as u32]);
        }
        f.omitted=Some(BlockRule::InlineStaticPosition);
        f.applies(BlockRule::InlineStaticPosition);
        f.applies(BlockRule::PlaceAlignedAboutItsPoint);
        ftrace(&[27,2,4],&[f.allows_cold_inline_dispatch() as u32]);
        f.omitted=None;
        ftrace(&[27,2,0],&[f.allows_cold_inline_dispatch() as u32]);
        ftrace(&[27,0,0],&[f.prepare_for_pool() as u32]);
        f.held=Some(Box::new(31usize));ftrace(&[27,0,1],&[f.prepare_for_pool() as u32]);
        for a in 0..4{
            for b in 0..4{
                let s=BoxStyle{position:[Position::Static,Position::Relative,Position::Absolute,Position::Fixed][a],hypothetical_inline:b>=2,..Default::default()};
                f.inline_place(&s);
            }
        }
    }
    for steps in [0,1,62,63,64,65]{
        for n in [0,1,2,3,u32::MAX]{
            for already in [0,1,2]{
                let mut b=Budget::new(n);b.charge(already);
                for cont in [0,1]{
                    let row=[28,steps,n,b.remaining,cont];
                    if n==0 || steps>=64{ftrace(&row,&[]);continue}
                    let mut q=Budget::new(b.remaining);
                    if b.remaining==n{q.charge(1);}
                    ftrace(&row,&[steps+1,q.spent,q.remaining,(cont==1&&steps+1<64&&q.remaining>0) as u32]);
                }
            }
        }
    }
    let mut seed=3914325u32;
    let mut value=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);U::from_raw(seed as i32)};
    for n in 0..1024u32{
        let f=|a:u32|(n>>a)&1;
        let (a,b,c,d,e,g,h,i,j,k)=(f(0),f(1),f(2),f(3),f(4),f(5),f(6),f(7),f(8),f(9));
        let (x,y,z)=(value(),value(),value());
        let side=if a==0{FloatSide::Left}else{FloatSide::Right};
        let clear=if a==0{b}else{c};
        let bottom=if clear!=0{(x+y).max(z)}else{x+y};
        let row=[12,a,b,side as u32,fw(x),fw(y),b,fw(z),c,fw(z)];
        if a>=b{ftrace(&row,&[])}else{ftrace(&row,&[1,a,fw(bottom),a+1])}
        ftrace(&[12,0,1,side as u32,fw(x),fw(y),b,fw(z),c,fw(z)],&[1,a,fw(bottom),1]);
        let phase=n%13;
        for index in [0,1,2]{
            let row=[25,phase,a,index,3,b];
            if a!=0{ftrace(&row,&[13,(index+1)%3,(index==2) as u32])}
            else if phase==12&&b==0{ftrace(&row,&[14])}else{ftrace(&row,&[phase])}
        }
        let row=[26,phase,fw(x),fw(y),c,d];
        ftrace(&row,&[match phase{4 if x<=y=>1,6 if c!=0=>2,9 if d!=0=>4,9=>5,_=>3}]);
        ftrace(&[27,1,a,b,c,d,e,g,h,i],&[1,a,b,c,d,e,g,h,i]);
        ftrace(&[27,3,a],&[a]);ftrace(&[27,4,a,b],&[a,b]);
        ftrace(&[29,n,a,a+b,c,d,e,e+g,h,i+j,i,k,n],&[n+b+c,d+g,h+j,i+j,k+n]);
        let mut row=[30,a,b,n,c,d,e];if b==0{row[3]=0;row[4]=0;row[5]=0;}
        ftrace(&row,&[a*b*n,a*b*c,a*b*d,a*e]);
        ftrace(&[31,a,b,c],&[if a*b!=0{1}else if a*c!=0{2}else{0},a*b*c]);
        ftrace(&[33,a,b,c],&[a*b,if a*b*c!=0{1}else{3},c*(1-a*b)]);
        let tag=n%3;
        let v=LayoutSum::from_raw(match tag{0=>i64::MAX,1=>i64::MIN,_=>x.raw() as i64});
        ftrace(&[5,tag,a,fw(y),fw(z),v.raw() as u32,(v.raw()>>32) as u32],&[(tag==2) as u32,a*fw(y),a*fw(z),fw(v.saturate_to_unit())]);
        let display=[Display::Block,Display::Flex,Display::Grid,Display::Table][(n%4) as usize];
        let s=BoxStyle{display,..Default::default()};
        let action=if tag==0{(c==1) as u32}else if tag==1&&d!=e{1}else{2};
        let fixed=(action==2&&g!=0&&h!=0) as u32;
        ftrace(&[32,display as u32,tag,c,d,e,g,h,fw(z)],&[solver(&s) as u32,action,fixed,fw(z)*fixed]);
    }
}

#[test]
fn frame_start_and_child_walk(){
    for n in 0..2048u32{
        let f=|a:u32|(n>>a)&1;
        let (a,b,c,d,e,g,h,i,j,k,m)=(f(0),f(1),f(2),f(3),f(4),f(5),f(6),f(7),f(8),f(9),f(10));
        let row=[10,a,b,0x7fffffff-c,d,e,g];
        ftrace(&row,&[if d!=0||a==1&&(b!=1||c!=0){0}else if e==1{1}else if a==0{2}else if g==0{3}else{4}]);
        let tag=n%3;
        let row=[13,a,b,tag,c,d,e,g,h,i,j,k,m,0,h,i];
        let state=if a==1&&b==0{if tag!=2&&c==0{2}else{1}}
            else if a==1&&b!=0&&tag==1&&e!=0&&g==0&&h!=0&&i==0&&j==0{3}
            else if tag!=2&&(c==0||d!=0){4}else{0};
        if state==4{ftrace(&row,&[4,(h|k|m),(i|k|m)])}else{ftrace(&row,&[state])}
        let display=if c==0{Display::Block}else{Display::Contents};
        let scan=n%3;
        ftrace(&[17,a,b,display as u32,scan],&[match (a,b,display,scan){
            (0,0,_,_)=>0,(0,_,_,_)=>1,(_,_,Display::Block,_)=>2,(_,_,_,0)=>3,(_,_,_,1)=>4,_=>5}]);
        ftrace(&[19,a,b,c,d],&[if a==1||b==0{0}else if c!=0{1}else if d!=0{2}else{0}]);
        let pos=[Position::Static,Position::Absolute,Position::Fixed,Position::Relative][(n%4) as usize];
        let opens=if tag==2||!matches!(pos,Position::Absolute|Position::Fixed){0}else if c!=0{1}else if d==0{g}else{e*2};
        ftrace(&[20,tag,pos as u32,c,d,e,g],&[opens]);
        let child=n%4;
        ftrace(&[22,child,c,scan,d],&[match child{
            0=>0,1=>1,2 if c==0&&scan==0=>2,2 if c==0&&scan==1=>5,_ if d==0=>4,_=>3}]);
        let real=if g==0{Display::Block}else{Display::None};
        let side=if h==0{FloatSide::None}else{FloatSide::Left};
        let row=[23,a,b,c,d,real as u32,tag,i,j,pos as u32,side as u32,k];
        let mut independent=a*(1-b);
        let mut preceding=c;
        let mut after=d;
        let action=if real==Display::None{independent=0;0}
        else if i==0&&tag!=2&&j!=0{1}
        else if matches!(pos,Position::Absolute|Position::Fixed){independent=0;if tag==2{0}else{2}}
        else{
            if side==FloatSide::None{preceding=1}
            if tag==2{3}else{if side==FloatSide::None{after=1}independent*=k;4}
        };
        ftrace(&row,&[action,independent,preceding,after]);
        let mode=if k==0{WritingMode::HorizontalTb}else{WritingMode::VerticalLr};
        ftrace(&[16,mode as u32,a],&[mode.is_vertical() as u32,if a!=0{10}else{11}]);
        let mut r=LayoutRect::default();r.width=U::from_raw(b as i32);r.height=U::from_raw(c as i32);
        let row=[7,mode as u32,pos as u32,b,c,d,e];
        let action=if e!=0{if matches!(pos,Position::Absolute|Position::Fixed){2}else{1}}else if has_scrollable_area(r){3}else{0};
        if mode.is_vertical(){ftrace(&row,&[])}else{ftrace(&row,&[action,d])}
    }
}

#[test]
fn different_column_rules_and_unused_question_fields(){
    for tag in [0,1]{
        let mut p=ConstraintSpace::default();
        p.percent_basis[1]=Some(U::from_raw(71));
        for rules in [BreakRules(0),BreakRules::COLUMN_CONTENT,BreakRules(2)]{
            p.fragmentainer=Some(Fragmentainer{break_rules:rules,available_block:U::MAX});
            let k=if tag==0{QuestionKind::Layout(p)}else{QuestionKind::Measure(p)};
            let f=MeasuredBlockFrame::new(&k);
            f.child_percent_basis();
            // Inactive intrinsic slots must not escape a reused input buffer.
            ftrace(&[1,tag,1,71,1,1],&[qtag(&f.kind),f.measured as u32]);
        }
    }
    for size in [i32::MIN,-1,0,1,i32::MAX]{
        let v=U::from_raw(size);
        ftrace(&[26,4,fw(v),fw(v)],&[1]);
    }
}

#[test]
fn fixed_answer_and_keyword_preflight(){
    for x in [i32::MIN,-1,0,1,1024,i32::MAX]{
        for y in [i32::MIN,-1,0,1,448,i32::MAX]{
            let _=LeafMetrics::fixed([U::from_raw(x),U::from_raw(y)]);
        }
    }
    for display in [Display::Contents,Display::Block,Display::Grid,Display::InlineFlex]{
        for k in [SizeKeyword::MinContent,SizeKeyword::MaxContent,SizeKeyword::FitContent,SizeKeyword::Stretch,SizeKeyword::Content]{
            let mut s=BoxStyle{display,..Default::default()};
            s.size[0]=LengthValue::Keyword(k);
            let _=s.layout_refusal("",&TextStyle::default());
        }
    }
}
