// Appended to a scratch copy of the grid crate root for private item access.
// The modules under test come byte for byte from the Rust pin.
fn directions() -> impl Iterator<Item = Writing> {
    use WritingMode::*;
    [HorizontalTb, VerticalRl, VerticalLr, SidewaysRl, SidewaysLr]
        .into_iter()
        .flat_map(|mode| [Direction::Ltr, Direction::Rtl].map(|direction| Writing { mode, direction }))
}

fn style_cases() {
    {
        use AlignItems::*;
        for v in [Normal, Stretch, Start, End, FlexStart, FlexEnd, Center, Baseline, LastBaseline] {
            println!("as_self\t{}\t{}", v as u32, as_self(v) as u32);
        }
    }
    {
        use JustifyContent::*;
        for v in [Normal, FlexStart, FlexEnd, Start, End, Center, SpaceBetween, SpaceAround, SpaceEvenly, Stretch] {
            println!("justify_content\t{}\t{}", v as u32, ContentAlign::from(v) as u32);
        }
    }
    {
        use AlignContent::*;
        for v in [Normal, Stretch, Start, End, FlexStart, FlexEnd, Center, SpaceBetween, SpaceAround, SpaceEvenly, Baseline, LastBaseline] {
            println!("align_content\t{}\t{}", v as u32, ContentAlign::from(v) as u32);
        }
    }
    use AlignSelf::*;
    use GridAlignment::*;
    let choices = [Auto, Normal, Stretch, Start, End, FlexStart, FlexEnd, Center, Baseline, LastBaseline];
    let mut cases = vec![];
    for value in choices {
        cases.push((0, value, false, Standard(value)));
        cases.push((1, value, false, Safe(value)));
    }
    for safe in [false, true] {
        cases.push((2, Auto, safe, SelfStart { safe }));
        cases.push((3, Auto, safe, SelfEnd { safe }));
        cases.push((4, Auto, safe, Left { safe }));
        cases.push((5, Auto, safe, Right { safe }));
    }
    for (tag, own, safe, alignment) in cases {
        for fallback in choices {
            if alignment != Standard(Auto) && fallback != Center { continue; }
            for axis in 0..2 {
                print!("alignment\t{tag}\t{}\t{}\t{}\t{axis}\t", own as u32, safe as u8, fallback as u32);
                for parent in directions() {
                    for child in directions() {
                        let (resolved, safe) = resolve_alignment(alignment, fallback, axis, parent, child);
                        print!("{:02x}", resolved as u8 + ((safe as u8) << 4));
                    }
                }
                println!();
            }
        }
    }
}

fn main() {
    style_cases();
    captured_style_cases();
    axes_cases();
    item_cases();
    limits_cases();
    container_cases();
    for w in directions() {
        let s=BoxStyle { writing:w,
            margin:[LengthValue::Px(-1.),LengthValue::Px(1.),LengthValue::Px(1.),LengthValue::Px(-1.)],
            ..Default::default() };
        let basis=Some(LayoutUnit::from_raw(i32::MAX-10));
        let result=resolve_stretch(&s,0,basis,basis,LayoutUnit::from_raw(0),&CalcTable::default()).unwrap().unwrap();
        println!("stretch_bits\t{}\t{}\t{}",w.mode as u32,w.direction as u32,result.raw());
    }
    child_cases();
    natural_cases();
}

fn pack(a: LayoutUnit, b: LayoutUnit) -> u64 {
    a.raw() as u32 as u64 | ((b.raw() as u32 as u64) << 32)
}

fn axes_cases() {
    use LayoutUnit as U;
    let u=U::from_raw;
    for writing in directions() {
        let mode=writing.mode as u32;
        let dir=writing.direction as u32;
        let edges=logical_sides(writing, sides([17,-31,43,59].map(u)));
        for (axis,[a,b]) in edges.into_iter().enumerate() {
            println!("edges_bits\t{mode}\t{dir}\t{axis}\t17\t-31\t43\t59\t{}",pack(a,b));
        }
        if dir==0 {
            let [a,b]=logical_size(writing,LayoutSize{width:u(-37),height:u(91)});
            let p=physical_size(writing,[u(-37),u(91)]);
            println!("size_bits\t{mode}\t0\t-37\t91\t{}",pack(a,b));
            println!("size_bits\t{mode}\t1\t-37\t91\t{}",pack(p.width,p.height));
        }
        for (i,b) in [(-7,11),(4_294_967_299,-4_294_967_300)] {
            let p=physical_offset(writing,[u(231),u(67)],[u(44),u(89)],[i,b]);
            println!("point_bits\t{mode}\t{dir}\t231\t67\t44\t89\t{i}\t{b}\t{}",pack(p.x,p.y));
        }
    }
    // Release subtraction wraps before narrowing. Exercise the first and
    // second subtraction separately, with an adjacent non-overflowing input.
    for (mode, pi, pb, ci, cb, i, b) in [
        (WritingMode::HorizontalTb, i32::MAX, 0, i32::MIN, 0, i64::MIN, 0),
        (WritingMode::VerticalLr, i32::MIN, 0, i32::MAX, 0, i64::MAX, i64::MIN),
        (WritingMode::HorizontalTb, -1, 0, 0, 0, i64::MIN, 0),
        (WritingMode::HorizontalTb, -1, 0, -1, 0, i64::MIN, 0),
        (WritingMode::HorizontalTb, -1, 0, 0, 0, i64::MAX, 0),
        (WritingMode::HorizontalTb, -1, 0, 1, 0, i64::MAX, 0),
        (WritingMode::VerticalRl, 0, 0, 0, 0, 0, i64::MIN),
        (WritingMode::VerticalRl, 0, -2, 0, 0, 0, i64::MAX),
        (WritingMode::VerticalRl, 0, -1, 0, 0, 0, i64::MIN),
        (WritingMode::VerticalRl, 0, -1, 0, -1, 0, i64::MIN),
        (WritingMode::VerticalRl, 0, -1, 0, 0, 0, i64::MAX),
        (WritingMode::VerticalRl, 0, -1, 0, 1, 0, i64::MAX),
    ] {
        let w=Writing{mode,direction:Direction::Rtl};
        let p=physical_offset(w,[u(pi),u(pb)],[u(ci),u(cb)],[i,b]);
        println!("point_bits\t{}\t{}\t{pi}\t{pb}\t{ci}\t{cb}\t{i}\t{b}\t{}",mode as u32,w.direction as u32,pack(p.x,p.y));
    }
    for [ax,ay,aw,ah,bx,by,bw,bh,dx,dy] in [
        [3,7,40,50,-2,10,60,20,-20,25],
        [-5,16,49,37,22,-6,38,51,40,-26],
        [0,7,1,2,77,80,0,4,7,11],
        [-2,-3,4,6,8,9,2,-1,-23,70],
        [i32::MIN,17,4,6,i32::MAX,i32::MIN,2,4,i32::MAX,-27],
    ] {
        let a=LayoutRect{x:u(ax),y:u(ay),width:u(aw),height:u(ah)};
        let b=LayoutRect{x:u(bx),y:u(by),width:u(bw),height:u(bh)};
        let r=union(a,b,LayoutPoint{x:u(dx),y:u(dy)});
        let h=border_box(LayoutSize{width:u(aw),height:u(ah)});
        for (part,answer) in [pack(r.x,r.y),pack(r.width,r.height),pack(h.x,h.y),pack(h.width,h.height)].into_iter().enumerate() {
            println!("rect_bits\t{part}\t{ax}\t{ay}\t{aw}\t{ah}\t{bx}\t{by}\t{bw}\t{bh}\t{dx}\t{dy}\t{answer}");
        }
    }
    let mut item=ItemGeometry {
        align:[AlignSelf::Normal;2],safe:[false;2],margin:[[None;2];2],
        space:ConstraintSpace::default(),origin:[0;2],size:[U::ZERO;2],fit_inline:false
    };
    use AlignSelf::*;
    for axis in 0..2 {
        for (k,align) in [Auto, Normal, Stretch, Start, End, FlexStart, FlexEnd, Center, Baseline, LastBaseline].into_iter().enumerate() {
            item.align[axis]=align;
            for (margins,safe,child) in [(3,false,12),(3,true,92),(3,false,92),(0,false,10),(1,true,8),(2,false,3),(2,true,102)] {
                item.margin[axis]=[(margins&1!=0).then_some(u(-11)),(margins&2!=0).then_some(u(7))];
                item.safe[axis]=safe;
                item.origin[axis]=if axis==0 { -4_294_967_299 } else { 109 };
                item.size[axis]=u(51);
                println!("offset_bits\t{axis}\t{k}\t{}\t{margins}\t-11\t7\t{}\t51\t{child}\t{}",safe as u8,item.origin[axis],item.offset(axis,u(child)) as u64);
            }
        }
        for (n,parent) in directions().enumerate() {
            for (j,child) in directions().enumerate() {
                let align=match j { 0=>Center,1..=4=>Baseline,_=>LastBaseline };
                let margins=if j==9 {1} else {3};
                item.align[axis]=align;
                item.margin[axis]=[Some(u(1)),(margins==3).then_some(u(2))];
                item.space.writing=child;
                let flags=(n+j)%4;
                let lines=Baselines{first:(flags&1!=0).then_some(u(-7)),last:(flags&2!=0).then_some(u(65))};
                let bits=item.baseline(parent,axis,u(101),lines).map_or(0,|(v,last)| v.raw() as u32 as u64 | (1<<32) | ((last as u64)<<33));
                println!("baseline_bits\t{axis}\t{}\t{margins}\t{}\t{}\t{}\t{}\t{flags}\t-7\t65\t101\t{bits}",align as u32,parent.mode as u32,parent.direction as u32,child.mode as u32,child.direction as u32);
            }
        }
    }
}

fn item_cases() {
    use GridAlignment::*;
    let mut parent=BoxStyle::default();
    let mut child=BoxStyle::default();
    let choices=[(Standard(AlignSelf::Auto),0), (Standard(AlignSelf::Center),7<<8),
                 (Safe(AlignSelf::End),1|(4<<8)),(SelfStart{safe:true},2|(1<<16)),
                 (SelfEnd{safe:false},3),(Left{safe:false},4),(Right{safe:true},5|(1<<16))];
    parent.align_items=AlignItems::FlexEnd;
    parent.writing=Writing{mode:WritingMode::VerticalRl,direction:Direction::Rtl};
    for (own,o) in choices {
        for (inherited,i) in choices {
            child.grid_item.justify_self=own;
            child.grid_item.align_self=inherited;
            parent.grid_container.justify_items=inherited;
            parent.grid_container.align_items=own;
            for axis in 0..2 {
                for v in [AlignSelf::Auto,AlignSelf::LastBaseline] {
                    child.align_self=v;
                    let (answer,safe)=item_alignment(&parent,&child,axis);
                    println!("item_bits\t1\t1\t0\t0\t{axis}\t5\t{}\t{o}\t{i}\t{i}\t{o}\t{}",v as u32,answer as u32 | ((safe as u32)<<8));
                }
            }
        }
    }
}

fn limits_cases() {
    use LayoutUnit as U;
    use LengthValue::*;
    use SizeKeyword::*;
    let u=U::from_raw;
    let values=[Auto,Keyword(MinContent),Keyword(MaxContent),Keyword(FitContent),
                Keyword(Stretch),Keyword(Content),Px(-0.),Px(10.),Percent(0.5)];
    let mut style=BoxStyle::default();
    let calc=CalcTable::default();
    let sizes=MinMaxSizes{min_content:u(61),max_content:u(741)};
    for n in 0..72 {
        let (pref,lo,hi)=(n%6,(n/3)%6,(n/11)%6);
        let flags=(n/5)%4;
        style.size[0]=values[pref];
        style.min_size[0]=values[lo];
        style.max_size[0]=values[hi];
        let input=IntrinsicInput { ignore_inline_bounds:flags&1!=0, ignore_preferred_inline_size:flags&2!=0, ..Default::default() };
        let limit=if n%2==0 { i32::MAX } else {410};
        let r=apply_container_inline_keywords(&style,&input,sizes,[u(9),u(limit)],u(21));
        println!("keywords_bits\t{pref}\t{lo}\t{hi}\t{flags}\t61\t741\t9\t{limit}\t21\t{}",pack(r.min_content,r.max_content));
    }
    let overflows=[Overflow::Visible,Overflow::Hidden,Overflow::Clip,Overflow::Scroll,Overflow::Auto];
    for x in overflows {
        for y in overflows {
            for gutter in [0,7] {
                style.overflow=[x,y];
                style.scrollbar_gutter=sides([u(gutter),u(0),u(-2),u(0)]);
                println!("overflow_bits\t{}\t{}\t0\t{gutter}\t0\t-2\t0\t{}",x as u32,y as u32,non_scrolling_overflow(&style) as u8);
            }
        }
    }
    for ratio in [None,Some(AspectRatio::new(2.,1.))] {
        for (tag,len) in [(0,Auto),(1,Px(0.))] {
            for (leaf,sizing) in [(0,LeafSizing::Intrinsic),(3,LeafSizing::Replaced{ratio_from_host:true})] {
                style.aspect_ratio=ratio;
                style.size[0]=len;
                style.leaf_sizing=sizing;
                println!("row_bits\t{}\t{tag}\t{leaf}\t{}",ratio.is_some() as u8,row_dependent_ratio(&style) as u8);
            }
        }
    }
    for w in directions() {
        let mut s=BoxStyle{writing:w,..Default::default()};
        s.border=sides([3,11,19,27].map(u));
        s.padding=[Px(1.),Px(2.),Px(3.),Px(4.)];
        let [a,b]=box_edges(&s,None,&calc).unwrap();
        println!("box_bits\t{}\t{}\t3\t11\t19\t27\t64\t128\t192\t256\t{}",w.mode as u32,w.direction as u32,pack(a,b));
        for flags in 0..8 {
            let lines=Baselines{first:(flags&1!=0).then_some(u(1)),last:(flags&2!=0).then_some(u(2))};
            let height=usize::from(!w.mode.is_vertical());
            let (pref,lo,hi)=match (flags+w.direction as usize)%4 {0=>(4,0,0),1=>(0,8,0),2=>(0,0,4),_=>(0,0,0)};
            s.size[height]=values[pref];
            s.min_size[height]=values[lo];
            s.max_size[height]=values[hi];
            let reads=(values[lo].reads_basis(&calc) as u32)<<1;
            let mut inputs=[[0usize;4];2];
            inputs[height]=[pref,lo,hi,reads as usize];
            let [a,b,c,d]=inputs[0];
            let [e,f,g,h]=inputs[1];
            println!("cyclic_bits\t{}\t{flags}\t{a}\t{b}\t{c}\t{d}\t{e}\t{f}\t{g}\t{h}\t{}",w.mode as u32,cyclic_baseline(&s,lines,flags&4!=0,&calc) as u8);
        }
    }
    let basis=Some(u(457));
    let reply=|v|match resolve_length(v,basis,&calc) {
        Ok(Some(x))=>(1u32,x.raw()), Ok(None)=>(0,0), Err(e)=>(2+e as u32,0)
    };
    let values=[Auto,Keyword(MinContent),Keyword(MaxContent),Keyword(FitContent),
                Keyword(Stretch),Keyword(Content),Px(-0.),Px(10.),Percent(0.5),
                Px(-1./64.),Px(-2./64.),Px(f32::NAN),Percent(f32::INFINITY)];
    let extra=[(9,0,10),(10,9,0),(11,5,12),(5,12,11),(12,10,9),(9,10,11)];
    for n in 0..90+extra.len() {
        let (pref,lo,hi)=if n<90 {(n%9,(n/3)%9,(n/8)%9)} else {extra[n-90]};
        let sizing=if n%2==0 {BoxSizing::ContentBox} else {BoxSizing::BorderBox};
        let mut s=BoxStyle{box_sizing:sizing,..Default::default()};
        s.size[0]=values[pref];
        s.min_size[0]=values[lo];
        s.max_size[0]=values[hi];
        s.border=sides([0,4,6,22].map(u));
        s.overflow=[Overflow::Hidden,Overflow::Visible];
        s.scrollbar_gutter=sides([0,3,0,2].map(u));
        let offer=[17,303,1123][n%3];
        for clamp in [0,1] {
            let result=if clamp==0 {resolve_fit_inline_width(&s,u(offer),basis,sizes,&calc)}
                else {clamp_stretch(&s,0,u(offer),basis,basis,&calc)};
            let bits=match result {Ok(v)=>v.raw() as u32 as u64,Err(e)=>(1u64<<32)|e as u64};
            let [(p,x),(l,y),(h,z)]=[pref,lo,hi].map(|i|reply(values[i]));
            let status=p|(l<<4)|(h<<8);
            let [pt,lt,ht]=[pref,lo,hi].map(|i|i.min(7));
            println!("fit_bits\t{clamp}\t{pt}\t{lt}\t{ht}\t{}\t31\t5\t{offer}\t61\t741\t{status}\t{x}\t{y}\t{z}\t{bits}",sizing as u32);
        }
    }
}

fn container_cases() {
    use LayoutUnit as U;
    use LengthValue::*;
    use SizeKeyword::*;
    let u=U::from_raw;
    let values=[Auto,Keyword(MinContent),Keyword(MaxContent),Keyword(FitContent),
                Keyword(Stretch),Keyword(Content),Px(-0.),Px(10.),Percent(0.5)];
    let mut cases=vec![(0,0,0,0,1,0),(0,7,0,0,1,0),(7,0,0,0,1,0),(4,0,0,0,0,0),
                       (0,0,0,0,3,0),(0,0,0,0,4,0),(0,0,0,0,1,3),(0,0,0,0,1,12),
                       (0,0,7,0,1,16),(0,0,0,0,1,16),(8,4,0,0,1,0),(0,0,0,7,2,0)];
    for n in 0..54 {
        cases.push((n%9,(n/3)%9,(n/5)%9,(n/7)%9,n%3,(n*7)%32));
    }
    for (n,(pref,block,lo,hi,ratio,flags)) in cases.into_iter().enumerate() {
        let w=directions().nth(n%10).unwrap();
        let s=BoxStyle {display: Display::Grid,writing:w,size:[values[pref],values[block]],
            min_size:[values[lo],Auto],max_size:[values[hi],values[7]],
            padding:[Px(1.),Px(0.),Px(2.),Px(0.)],border:sides([11,13,17,19].map(u)),
            justify_content:JustifyContent::Center,align_content:AlignContent::LastBaseline,
            overflow:[Overflow::Visible,Overflow::Clip],box_sizing:if flags&16!=0 {BoxSizing::BorderBox} else {BoxSizing::ContentBox},
            aspect_ratio:match ratio {0=>None,1=>Some(AspectRatio::new(3.,2.)),2=>Some(AspectRatio::new(0.,2.)),
                3=>Some(AspectRatio::new(f32::NAN,2.)),_=>Some(AspectRatio::new(f32::INFINITY,2.))},
            ..Default::default()};
        let percent_basis=[Some(u(927)),Some(u(335))];
        let kind=if flags&8!=0 {QuestionKind::Intrinsic(IntrinsicInput{writing:w,env:EnvRevision(71),percent_basis,
                definite_block:(flags&4!=0).then_some(u(411)),ignore_inline_bounds:true,..Default::default()})}
            else {QuestionKind::Layout(ConstraintSpace{writing:w,env:EnvRevision(71),percent_basis,
                available:[Available::Definite(u(781)),Available::MaxContent],
                fixed:[(flags&1!=0).then_some((u(725),Definite(flags&2!=0))),(flags&4!=0).then_some((u(411),Definite(true)))],
                ..Default::default()})};
        let answers=match BoxGeometry::new(&s,&kind,&CalcTable::default()) {
            Err(e)=>vec![(1u64<<40)|match e { UnitDiagnostic::NanInput=>0,UnitDiagnostic::Saturated=>2, UnitDiagnostic::NeedsIntrinsicSize=>4,_=>panic!("{e:?}") }],
            Ok(g)=>{
                let offer=match g.available[0] { Available::Definite(_)=>0,Available::MinContent=>1,Available::MaxContent=>2 };
                let f=g.basis[0].is_some() as u64 | ((g.basis[1].is_some() as u64)<<1) | ((g.definite_block as u64)<<2) |
                    ((g.ratio_minimum[0] as u64)<<3) | ((g.ratio_minimum[1] as u64)<<4) | (offer<<5) |
                    ((g.align[0] as u64)<<7) | ((g.align[1] as u64)<<10) | (g.env.0<<16);
                vec![pack(g.start[0],g.start[1]),pack(g.edges[0],g.edges[1]),
                    pack(g.basis[0].unwrap_or_default(),g.basis[1].unwrap_or_default()),
                    pack(g.limits[0][0],g.limits[0][1]),pack(g.limits[1][0],g.limits[1][1]),f]
            }
        };
        for (part,bits) in answers.into_iter().enumerate() {
            println!("container_bits\t{part}\t{}\t{}\t{pref}\t{block}\t{lo}\t{hi}\t{ratio}\t{flags}\t{bits}",w.mode as u32,w.direction as u32);
        }
    }
}

fn child_cases() {
    use LayoutUnit as U;
    use LengthValue::*;
    use SizeKeyword::*;
    use GridAlignment::*;
    let u=U::from_raw;
    let values=[Auto,Keyword(MinContent),Keyword(MaxContent),Keyword(FitContent),
                Keyword(Stretch),Keyword(Content),Px(-0.),Px(10.),Percent(0.5)];
    let calc=CalcTable::default();
    let mut cases=vec![];
    for flags in 0..32 {
        for (ai,ab) in [(1,1),(2,2),(3,1)] {
            cases.push((0,0,0,ai,ab,flags,0,0,0,0));
        }
    }
    for n in 0..55 {
        cases.push((n%5,n%2,(n/5)%5,n%3+1,(n/3)%3+1,n%32,n%4,(n/7)%9,(n/2)%9,n%9));
    }
    cases.extend([(0,0,0,1,1,9,0,0,8,0),(0,0,0,1,1,9,0,7,0,0),
                  (0,0,0,1,1,1,0,0,0,5),(1,1,1,3,1,8,0,0,0,0)]);
    let available=|a|match a { Available::Definite(x)=>(0u64,x),Available::MinContent=>(1,U::ZERO),Available::MaxContent=>(2,U::ZERO) };
    for (pm,pd,cm,ai,ab,flags,ma,low,high,block) in cases {
        let p=BoxStyle{writing:directions().nth(pm*2+pd).unwrap(),..Default::default()};
        let parent=BoxGeometry::new(&p,&QuestionKind::Layout(ConstraintSpace{writing:p.writing,env:EnvRevision(81),..Default::default()}),&calc).unwrap();
        let align=[AlignSelf::Auto,AlignSelf::Normal,AlignSelf::Stretch,AlignSelf::Start];
        let mut s=BoxStyle{writing:directions().nth(cm*2).unwrap(),border:sides([15,15,15,15].map(u)),
            box_sizing:if flags&16!=0 {BoxSizing::BorderBox} else {BoxSizing::ContentBox},
            leaf_sizing:if flags&4!=0 {LeafSizing::Replaced{ratio_from_host:true}} else {LeafSizing::Intrinsic},
            aspect_ratio:(flags&8!=0).then_some(AspectRatio::new(3.,2.)),
            size:[Auto,values[block]],min_size:[Auto,values[low]],max_size:[Auto,values[high]],
            margin:[Px(11./64.),Px(-5./64.),if ma&2!=0 {Auto} else {Px(3./64.)},if ma&1!=0 {Auto} else {Px(7./64.)}],
            ..Default::default()};
        s.grid_item.justify_self=Safe(align[ai]);
        s.grid_item.align_self=Standard(align[ab]);
        let answers=match ItemGeometry::new((&parent,&p),(&s,flags&1!=0),[(-109,u(719)),(57,u(313))],flags&2!=0,&calc) {
            Err(UnitDiagnostic::NeedsIntrinsicSize)=>vec![(1u64<<40)|4],
            Err(e)=>panic!("{e:?}"),
            Ok(g)=>{
                let space=&g.space;
                let [fi,fb]=space.fixed;
                let [bi,bb]=space.percent_basis;
                let [(ti,i),(tb,b)]=space.available.map(available);
                let mask=g.margin.iter().flatten().enumerate().fold(0u64,|a,(n,x)| a|((x.is_some() as u64)<<n));
                let bits=mask|((g.fit_inline as u64)<<4)|((g.safe[0] as u64)<<5)|((g.safe[1] as u64)<<6)|
                    ((fi.is_some() as u64)<<7)|((fb.is_some() as u64)<<8)|((bi.is_some() as u64)<<9)|((bb.is_some() as u64)<<10)|
                    ((space.new_formatting_context as u64)<<11)|(ti<<12)|(tb<<14)|(space.env.0<<16);
                let ratio=match g.ratio_block_size(&s,u(30),&calc) {
                    Ok(None)=>0,Ok(Some(x))=>(1u64<<32)|(x.raw() as u32 as u64),
                    Err(UnitDiagnostic::NeedsIntrinsicSize)=>(1u64<<40)|4,Err(e)=>panic!("{e:?}")};
                let margins=g.margin.map(|v|pack(v[0].unwrap_or_default(),v[1].unwrap_or_default()));
                vec![pack(fi.unwrap_or_default().0,fb.unwrap_or_default().0),pack(i,b),
                    pack(bi.unwrap_or_default(),bb.unwrap_or_default()),margins[0],margins[1],ratio,bits]
            }
        };
        for (part,bits) in answers.into_iter().enumerate() {
            println!("child_bits\t{part}\t{pm}\t{pd}\t{cm}\t{ai}\t{ab}\t{flags}\t{ma}\t{low}\t{high}\t{block}\t{bits}");
        }
    }
}

// Check the stopped lane's serialized fixture inputs against the original
// style module before replaying them in exactly the same order in K.
fn captured_style_cases() {
    let data=include_bytes!(concat!(env!("GRID_CAPTURE"), "/vectors.bin"));
    let mut words=data.chunks_exact(4).map(|b|u32::from_le_bytes(b.try_into().unwrap()));
    let align=|tag:u32|{
        use AlignSelf::*;
        [Auto,Normal,Stretch,Start,End,FlexStart,FlexEnd,Center,Baseline,LastBaseline][tag as usize]
    };
    let writing=|m,d|directions().nth((m*2+d) as usize).unwrap();
    let mut count=0;
    while let Some(n)=words.next() {
        let m=words.next().unwrap();
        let x:Vec<_>=words.by_ref().take(n as usize).collect();
        let y:Vec<_>=words.by_ref().take(m as usize).collect();
        match x[0] {
            1=>{
                use AlignItems::*;
                let a=[Normal,Stretch,Start,End,FlexStart,FlexEnd,Center,Baseline,LastBaseline][x[1] as usize];
                assert_eq!(y,[as_self(a) as u32]);
                println!("as_self\t{}\t{}",x[1],y[0]);
            }
            2=>{
                use GridAlignment::*;
                let safe=x[3]!=0;
                let value=match x[1] {
                    0=>Standard(align(x[2])),1=>Safe(align(x[2])),2=>SelfStart{safe},3=>SelfEnd{safe},
                    4=>Left{safe},5=>Right{safe},_=>panic!("alignment tag")
                };
                let (a,s)=resolve_alignment(value,align(x[4]),x[5] as usize,writing(x[6],x[7]),writing(x[8],x[9]));
                assert_eq!(y,[a as u32,s as u32]);
                print!("captured");
                for v in &x[1..] { print!("\t{v}"); }
                println!("\t{}",y[0]|(y[1]<<8));
            }
            3=>{
                use JustifyContent::*;
                let a=[Normal,FlexStart,FlexEnd,Start,End,Center,SpaceBetween,SpaceAround,SpaceEvenly,Stretch][x[1] as usize];
                assert_eq!(y,[ContentAlign::from(a) as u32]);
                println!("justify_content\t{}\t{}",x[1],y[0]);
            }
            4=>{
                use AlignContent::*;
                let a=[Normal,Stretch,Start,End,FlexStart,FlexEnd,Center,SpaceBetween,SpaceAround,SpaceEvenly,Baseline,LastBaseline][x[1] as usize];
                assert_eq!(y,[ContentAlign::from(a) as u32]);
                println!("align_content\t{}\t{}",x[1],y[0]);
            }
            _=>panic!("unknown capture"),
        }
        count+=1;
    }
    assert_eq!(count,449);
}
