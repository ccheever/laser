fn view_cases() {
    use WhiteSpace::*;
    let mut data=vec![];
    let mut examples=vec![Items::default(), Items::plain("a \r\n b"), Items::plain("c漢👋"), Items::plain("x\u{200e}\t\u{ad} y")];
    for paint in [true,false] {
        for place in [true,false] {examples.push(box_items(paint,place));}
    }
    for mode in [Normal,PreLine,Pre] {
        if mode == Pre { examples.push(Items::plain(&"界".repeat(1025))); }
        let styles=[TextStyle{white_space:mode,..Default::default()},
                    TextStyle{white_space:PreLine,..Default::default()}];
        if mode == Normal {examples.extend(audit_cases!(items));}
        for items in &examples {
            let mut input = capture(items, mode, 3, 254);
            let f=phase::phase_one(items,&styles);
            let mut flags=(f.has_paint_positions as u32)<<2 | (f.has_place as u32)<<3;
            if f.cells.len()>1024 && f.text.len()!=f.cells.len(){flags|=16}
            let mut copied=Flow::default();
            for (i,c) in f.cells.iter().enumerate() {
                if f.source(i)!=(c.byte()..c.byte()+c.ch().len_utf8()) {flags|=1}
                if f.style(i)!=0 {flags|=2}
                copied.push_copied_cell(&f,i);
            }
            words(&mut input,&[flags]);
            for (i,c) in f.cells.iter().enumerate() {
                let (tag,payload)=match f.cell_kind(i) {
                    ItemKind::Text=>(0,0), ItemKind::ForcedBreak=>(5,0), ItemKind::Tab=>(6,0), ItemKind::SoftHyphen=>(7,0),
                    ItemKind::EmptyInline {decorated}=>(3,decorated as u32), ItemKind::BidiControl(ch)=>(8,ch as u32),
                    ItemKind::AtomicInline{..}=>(4,items.items().iter().position(|it|it.kind==f.cell_kind(i)).unwrap() as u32),
                    _=>unreachable!(),
                };
                let same=if i==0 {true} else {f.same_text_item(i-1,i)};
                let shape=if f.space_or_hyphen_shapes.contains(&(i as u32)) { i as u32 } else { u32::MAX };
                words(&mut input,&[tag,payload,copied.byte(i) as u32,same as u32,shape]);
                assert_eq!(*c,copied.cells[i]);
            }
            for i in 0..=f.cells.len() {
                let b=f.byte(i);
                let dec=f.opening_decorations_at(b).map(|v|v as u32+1).sum::<u32>();
                words(&mut input,&[f.edges_at(b).count() as u32,dec,f.opens_inline_at(b) as u32,
                                   f.resumes_outer_text_at(b) as u32]);
            }
            words(&mut data,&[input.len() as u32]);data.extend(input);
        }
    }
    std::fs::write("views.bin",data).unwrap();
}
