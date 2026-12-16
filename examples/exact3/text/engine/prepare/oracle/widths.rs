// Capture actual inputs before the stock prefix loop and its published output.
for mode in [WhiteSpace::BreakSpaces,WhiteSpace::PreWrap,WhiteSpace::Normal,WhiteSpace::Pre] {
    for raw in ["","a","  a b  \n\t","a\u{ad}b  ","ab אב c"," \n"," \t\n    "] {
        let mut items=Items::plain(raw);
        items.push(ItemKind::EmptyInline{decorated:false},raw.len()..raw.len(),0);
        let style=TextStyle{white_space:mode,..Default::default()};
        let p=Prepared::prepare(&items,&[style],Settings::default(),&mut DeterministicShaper::default(),None).unwrap();
        let n=p.flow.cells.len();
        let mut row=vec![n as u32,p.break_space_items().len() as u32];
        for r in p.break_space_items(){row.extend([r.start as u32,r.end as u32]);}
        for (i,c) in p.flow.cells.iter().enumerate(){
            let mut mask=0;
            for (j,b) in [c.is_text(),mode==WhiteSpace::BreakSpaces,c.is_forced_break(),
                i>0 && c.is_forced_break() && p.flow.same_text_item(i-1,i),
                c.is_empty_inline(),c.is_undecorated_empty(),!p.flow.source(i).is_empty(),
                p.flow.opening_decorations_at(c.byte()).last()==Some(false),whitespace::collapses(mode),c.is_place()].into_iter().enumerate(){
                mask|=(b as u32)<<j;
            }
            let initial=TE_ADVANCES.with(|v|v.borrow()[i]);
            let last=p.trim_end.get(i+1).copied().unwrap_or((i+1) as u32);
            let first=p.trim_start.get(i).copied().unwrap_or(i as u32);
            row.extend([mask,c.ch() as u32,p.bidi.level(i).unwrap_or(255) as u32,whitespace::phase_two(mode) as u32,first,last]);
            for v in [initial,p.prefix[i+1]] {row.extend([v.to_bits() as u32,(v.to_bits()>>32) as u32]);}
        }
        emit(&row);
    }
}
