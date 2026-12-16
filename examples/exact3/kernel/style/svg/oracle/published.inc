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
}
