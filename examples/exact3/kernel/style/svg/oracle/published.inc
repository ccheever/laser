fn published() {
    use exact_kernel_style::{
        style::{profiled, roles, theme}, Color, ColorValue,
    };
    let _profiles = profiled::declarations([("--Brand","svg.icc","auto")]);
    let _theme = theme::declarations([("sky", "light-dark(#123,#456)", false)]);
    let _ = theme::take_named();
    for text in [
        "sky", "url(#g) sky", "CanvasText", "AccentColor", "-exact-label",
        "light-dark(#abc, #123)", "color(display-p3 1 0 0)", "lab(58% 21 9)",
        "-exact-platform-color(web blue, #456)", "-exact-platform-color(#345)",
        "color(--Brand 1 0 0)", "color(--Brand 0 1 0)", "color(--no 0 1 0)",
        "url(#g) -exact-label", "url(#g) CanvasText", "missing"
    ] {
        let v = Paint::parse(text);
        let bits = v.as_ref().map(|p| {
            let at = |dark| p.resolve(ColorValue::Fixed(Color(1)),dark).map(|c|c.0);
            (p.css(),p.wire(),at(false),at(true),p.fallback().map(|f| f.css()))
        });
        println!("published {text:?} {bits:?} {}",theme::take_named());
        let filter=filter::FilterList::parse(&format!("drop-shadow(1px 2px {text})"));
        println!("published filter {:?}",filter.map(|v|(v.css(),v.wire())));
    }
    let id=roles::role("CanvasText").unwrap();
    let role=ColorValue::Role(id);
    let p=Paint::Color(role);
    let table=roles::Roles::new(vec![(id,ColorValue::Fixed(Color(0x429acdff)))]);
    {
        let _scope=roles::bind(&table);
        let _live=roles::live_properties(true);
        println!("published live {:?} {:?} {:?}",p.css(),p.wire(),p.resolve(role,true));
    }
    roles::set_reported([(role,false,Color(0x101010ff)),(role,true,Color(0x202020ff))]);
    println!("published reports {:?} {:?}",p.resolve(role,false),p.resolve(role,true));
    roles::set_reported([]);
    let moving=Paint::Color(ColorValue::Moving([-100,200,3000],91));
    println!("published moving {:?} {:?}",moving.css(),moving.resolve(role,true));
    use exact_kernel_style::style::env::{self,Edge,Rect,Region,SegmentVar};
    env::link();
    let mut env=Env::new(4.,3.,2.,1.).with_segments(2,1,vec![Rect::new(0.,0.,20.,10.),Rect::new(40.,0.,23.,10.)]);
    env.regions=Some([[13.,14.,15.,16.];5]);
    env.local=Some([17.,18.,19.,20.]);
    let vp=Viewport{width:93.,height:38.,env:&env};
    for d in [D::Env(Edge::Top,2.), D::Region(Region::LayoutMargins,Edge::Bottom,-1.),
              D::Segment(SegmentVar::Right,1,0,1.), D::Segment(SegmentVar::Width,5,0,0.),
              D::parse_calc("min(50%, env(safe-area-inset-top))").unwrap(),
              D::parse_calc("max(5%, var(--exact-safe-area-inset-top))").unwrap()] {
        println!("published viewport {:?} {:?} {:?}",vp.x(d.clone()).to_bits(),
                 vp.resolve(d.clone(),33.).map(f32::to_bits),vp.coord(Some(d),0.25,99.).to_bits());
    }
}
