fn expected_structure(doc:&Node)->Vec<i32>{
    let mut wrapped=doc.clone();
    let mut map=vec![];
    let mut owners=vec![];
    let count=wrap_text(&mut wrapped,&mut map,&mut 0,&mut owners);
    let eligible=!(fixed_or_unrooted(doc,true)||any(doc,&line_left_baseline)||positioned_left_or_right(doc,None));
    let text=!any(doc,&|n| {
        matches!(n.get(Kind::WhiteSpace),Some(P::WhiteSpace(w)) if !matches!(w,WhiteSpace::Normal | WhiteSpace::Nowrap))
        ||matches!(n.get(Kind::TextAlign),Some(P::TextAlign(TextAlign::Center | TextAlign::Justify)))
    });
    let mut out=vec![has_percentage(doc) as i32,count as i32,eligible as i32,text as i32];
    for n in map {out.extend([n as i32,-1,0,0,0]);}
    for (n,span) in owners{out[5+5*n]=span as i32;}
    let mut compared=vec![];
    block_level(doc,Display::Block,true,&mut 0,&mut compared);
    for (n,own,empty) in compared{out[6+5*n..9+5*n].copy_from_slice(&[1,own as i32,empty as i32]);}
    out
}

fn examples()->Vec<Node>{
    use crate::property::{Border,Extent,Length,Ratio};
    let mut v=vec![Node::default(),Node{element:Element::Button,..Node::default()}];
    for element in [Element::Div,Element::Button,Element::image(40,7),Element::Span] {
        for sizing in [BoxSizing::ContentBox,BoxSizing::BorderBox]{
            for width in [0,4,5,11,65530,65531,65535] {
                v.push(Node{element,..Node::default()}.with(P::Width(Size::Px(width)))
                .with(P::MinHeight(Size::Px(33))).with(P::MaxWidth(Maximum::Length(Extent::Px(width))))
                .with(P::PaddingLeft(Extent::Px(2))).with(P::BorderRight(Border(3)))
                .with(P::PaddingBottom(Extent::Px(7))).with(P::BoxSizing(sizing)));
            }
        }
    }
    for child in [P::Width(Size::Percent(25)),P::Width(Size::Units(33)),P::Height(Size::Auto),P::MaxWidth(Maximum::None),
        P::PaddingLeft(Extent::Percent(1)),P::FlexBasis(Size::Auto),P::FlexBasis(Size::Px(1)),
        P::AspectRatio(Ratio::new(1,2)),P::Direction(Direction::Rtl),
        P::Position(Position::Absolute),P::Position(Position::Fixed),P::Position(Position::Relative),
        P::AlignSelf(AlignSelf::Baseline),P::WhiteSpace(WhiteSpace::PreLine),P::TextAlign(TextAlign::Justify),
        P::TextAlign(TextAlign::Left),P::Float(FloatSide::Left),P::Clear(ClearSide::Right),
        P::MarginLeft(Length::Px(-7)),P::Right(Length::Percent(5)),
        P::JustifySelf(JustifySelf::Justify(Justify::Position{place:Place::Right,safe:true}))]{
        let n=Node{text:"\u{a0}\t\u{2000}".into(),..Node::default()}.with(child);
        v.push(n.clone());
        v.push(Node{children:vec![n.clone()],text:"A".into(),..Node::default()}
            .with(P::FlexDirection(FlexDirection::Column)).with(P::Display(Display::Flex)));
    }
    for position in [Position::Static,Position::Absolute,Position::Relative,Position::Fixed]{
        let c=Node::default().with(P::Position(Position::Absolute));
        let parent=Node{children:vec![c],..Node::default()}.with(P::Position(position));
        v.push(Node{children:vec![parent.clone()],..Node::default()});
        v.push(parent.with(P::JustifyItems(Justify::Position{place:Place::Left,safe:false})));
    }
    for seed in [1,23,51,1186,9167,9323,9227] {v.push(crate::generate::generate(seed));}
    v
}

fn differences()->Vec<(Frames,Frames,Vec<usize>)>{
    let mut cases=vec![];
    let f=Frame{rect:[-2,4,41,53],scroll:[60,70],..Default::default()};
    for which in 0..9{
        let mut b=f.clone();
        match which{
            1=>b.rect[2]+=1,2=>b.port=Some([0;4]),3=>b.scroll[1]-=1,
            4=>b.text=Some(vec![]),5=>b.fragments=Some(vec![[3;4]]),
            6=>b.pieces=Some(vec![[4;4]]),7=>{b.port=Some([4;4]);b.text=Some(vec![]);}
            _=>{}
        }
        let a=vec![None,Some(f.clone()),Some(f.clone())];
        let other=if which==0{None}else{Some(b)};
        let v=vec![other,None,Some(f.clone())];
        cases.push((a.clone(),v.clone(),vec![1,2,0]));
        cases.push((a,v,vec![1,0,2]));
    }
    cases
}
