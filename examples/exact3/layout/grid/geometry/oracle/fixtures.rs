use super::*;
#[test]
fn gd_style_domain() {
    use AlignItems::*;
    for a in [Normal,Stretch,Start,End,FlexStart,FlexEnd,Center,Baseline,LastBaseline] { as_self(a); }
    {
        use JustifyContent::*;
        for a in [Normal,Stretch,Start,End,FlexStart,FlexEnd,Center,SpaceBetween,SpaceAround,SpaceEvenly] { ContentAlign::from(a); }
    }
    {
        use AlignContent::*;
        for a in [Normal,Stretch,Start,End,FlexStart,FlexEnd,Center,SpaceBetween,SpaceAround,SpaceEvenly,Baseline,LastBaseline] { ContentAlign::from(a); }
    }
    use WritingMode::*;
    let mut seed=918273645u32;
    let mut next=|| { seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed>>16 };
    let writing=|n:u32|Writing{mode:[HorizontalTb,VerticalRl,VerticalLr,SidewaysRl,SidewaysLr][n as usize%5],direction:if n%2==0{Direction::Ltr}else{Direction::Rtl}};
    for i in 0..400 {
        use GridAlignment::*;
        let a=wire::align((i/6)%10);
        let safe=next()%2==1;
        let v=[Standard(a),Safe(a),SelfStart{safe},SelfEnd{safe},Left{safe},Right{safe}][i as usize%6];
        resolve_alignment(v,wire::align(next()%10),next() as usize%2,writing(next()),writing(next()));
    }
}
