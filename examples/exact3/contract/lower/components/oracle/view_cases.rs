fn view_cases(out:&mut std::fs::File) {
    use std::io::Write;
    let mut sources=vec![CHOOSING.to_owned()];
    for root in ["view","column","row","text","progress","svg","button","link","input","circle","hr","image","scroll","table"] {
        sources.push(format!("component App\n  view\n    {root}\n"));
    }
    for tag in ["g","path","circle","rect","line","polyline","polygon","image","text","svg","hr","button","input","link","scroll"] {
        for parent in ["column","svg"]{
            sources.push(format!("component App\n  view\n    {parent}\n      {tag}\n"));
        }
    }
    for name in PLACED_ATTRS.iter().copied().chain(["navigation","navigationBar","a11y-merge","class","press","appearance","color"]){
        for tag in ["column","button"] {
            sources.push(format!("component App\n  view\n    {tag} {name}=\"auto\"\n"));
        }
    }
    for src in ["column\n      if true\n        text \"x\"","svg\n      if true\n        circle r=2","column\n      Child()","row\n    column"]{
        sources.push(format!("component App\n  view\n    {src}\n"));
    }
    let common=contract_syntax::parse("component App\n  view\n    text \"x\"\n").unwrap();
    let checked=contract_types::check(&common,crate::is_module_tag).unwrap();
    for source in sources {
        let input=contract_syntax::parse(&source).unwrap_or_else(|e|panic!("{source} {e:?}"));
        let c=&input.components[0];
        let (mut text,mut rows)=(Vec::new(),Vec::new());
        view_events(c,&mut text,&mut rows);
        for classes in [false,true]{
            let display=display_only(c,classes);
            let mut feature=false;
            let framed=crate::components_frames::framed_candidate(c,&checked.types.components[0],classes,&mut feature);
            writeln!(out,"view\t{}\t{}\t{}\t{}\t{}",std::str::from_utf8(&text).unwrap(),words(&rows),
                u32::from(classes),u32::from(display),u32::from(framed)+u32::from(feature)).unwrap();
        }
    }
}
