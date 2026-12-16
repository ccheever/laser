let mut sh=DeterministicShaper{em:1.0};
for (text,a,b,insert) in [
    ("",0,0,"blue "),("prefix ابت ",14,14,"123"),("abc e\u{301} def",5,5,"\u{300}"),
    ("one two three four five six seven eight nine ten",14,18,"x"),
    ("----- a א",6,7,"א"),("🇦🇧🇨🇩🇪🇫🇬",0,4,""),
    ("words before א . . . א tail text",22,22,"a"),
    ("one two three four five six seven eight nine ten",0,0,"a much longer first line "),
    ("red blue green yellow red blue green yellow red blue green yellow red blue green yellow",5,6,"orange "),
    ("red blue green yellow red blue green yellow red blue green yellow red blue green yellow",75,76,"  "),
]{
    for mode in 0..3{
        let style=TextStyle{unicode_bidi:if mode==2{UnicodeBidi::Plaintext}else{UnicodeBidi::Normal},..Default::default()};
        let mut p=ParagraphState::new(text.into(),style,Settings{width:LayoutUnit::from_raw(14*64),..Default::default()},Epoch(0),&mut sh,None).unwrap();
        let bands=|_:LayoutUnit,_|vec![(LayoutUnit::ZERO,LayoutUnit::from_raw(14*64))];
        let edit=EditReceipt{range:a..b,new_text:insert.into(),epoch:Epoch(1)};
        let mut row=vec![mode,text.len()as u32,a as u32,b as u32,insert.len()as u32,p.expanded_edge(a,true)as u32,p.expanded_edge(b,false)as u32,p.lines.len()as u32];
        for (l,c) in p.lines.iter().zip(&p.cache) {
            row.extend([l.source.start as u32,l.source.end as u32,l.bytes.start as u32,l.block.raw()as u32,c.restart.is_some()as u32]);
        }
        let m=p.apply(edit,&mut sh,if mode==1{Some(&bands)}else{None}).unwrap();
        row.push(p.text.len() as u32);
        row.extend(p.text.bytes().map(u32::from));
        row.extend([m.existing_cp_in_windows as u32,m.new_cp_in_windows as u32,m.existing_lines_revisited as u32,m.new_lines_emitted as u32]);
        TE_DRIVER.with_borrow_mut(|v|row.append(v));
        emit(&row);
    }
}
