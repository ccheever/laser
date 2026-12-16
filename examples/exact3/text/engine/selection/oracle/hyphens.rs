for f in [Following::WithinText,Following::HangingItem,Following::TrailingItem,Following::Hidden]{
 for through in [-2.,0.,1.,1.015625,1.01562500001,2.]{
 let mut row=vec![0,f as u32,f.shows(through,1.)as u32];for v in [through,1.]{row.extend([v.to_bits()as u32,(v.to_bits()>>32)as u32]);}emit(&row);
 }
}
for kind in 0..16u32{
 let same=kind&1!=0;
 let trailing=kind&2!=0;
 let start=kind&4!=0;
 let hanging=kind&8!=0;
 emit(&[1,kind,te_following(same,trailing,start,hanging)as u32]);
}
for word in [0.,1.,2.,3.]{
 for available in [0.,1.,2.,5.,100.]{
 let p=Prepared::prepare(&Items::plain("abc"),&[TextStyle::default()],Settings::default(),&mut DeterministicShaper::default(),None).unwrap();
 for end in 1..=3{
 let result=decoration_displaces(p.as_ref(),0,end,word,available);
 let mut row=vec![2,end as u32,result as u32];for v in [word,available,p.prefix[end]-p.prefix[1]]{row.extend([v.to_bits()as u32,(v.to_bits()>>32)as u32]);}emit(&row);
 }
 }
}
let mut seed = 0xd34db33fu32;
for mode in [WhiteSpace::Normal,WhiteSpace::PreWrap,WhiteSpace::BreakSpaces,WhiteSpace::Pre] {
    let styles = [mode, WhiteSpace::PreWrap].map(|white_space| TextStyle { white_space, ..Default::default() });
    for case in 0..=96 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut items = Items::plain("a\u{ad}");
        let spaces = " ".repeat(case%4);
        let i = if case == 96 {
            // A different middle style breaks WithinText but the last space
            // rejoins the first item's style before an opening inline.
            items.push_text(" ",3,0);
            items.push_text(" ",4,1);
            items.push_text(" ",5,0);
            6
        } else {
            items.push_text(&spaces,3,usize::from(seed&1!=0));
            3+spaces.len()
        };
        let node=NodeKey { index: 0, generation: 0 };
        let z=LayoutUnit::ZERO;
        if case&4!=0 {
            items.push(ItemKind::AtomicInline {node,width:z,height:z,baseline:z,
                vertical_align:VerticalAlign::Baseline,out_of_flow:true},i..i,0);
        }
        if case&8!=0 || case==96 {
            items.push(ItemKind::InlineBoxStart {node,direction:Direction::Ltr,continuation:false,
                padding_start:z,border_start:z,margin_start:z,vertical_align:VerticalAlign::Baseline,
                paint_only:false},i..i,0);
        }
        if case&16==0 { items.push_text("x",i,0); }
        if case&8!=0 || case==96 {
            items.push(ItemKind::InlineBoxEnd {node,padding_end:z,border_end:z,margin_end:z},i+1..i+1,0);
        }
        let f = whitespace::phase_one(&items,&styles);
        let levels: Vec<_> = (0..f.cells.len()).map(|i| Some(((seed>>i)&1)as u8)).collect();
        let (end,kind) = following(&f,&styles,&levels,1).map_or((0,4),|(e,k)|(e,k as u32));
        let mut row=vec![3,end as u32,kind];
        for (i,c) in f.cells.iter().enumerate().skip(2) {
            row.extend([c.selection_bits(),styles[f.style(i)].white_space as u32,
                        f.same_text_item(1,i) as u32,f.opens_inline_at(c.byte()) as u32,
                        levels[i].unwrap() as u32]);
        }
        emit(&row);
    }
}
for direction in [Direction::Rtl,Direction::Ltr] {
    for mode in [WhiteSpace::PreWrap,WhiteSpace::Normal] {
        let mut p=Prepared::new(&Items::plain("a\u{ad} b"),&[TextStyle {white_space:mode,..Default::default()}],
            Settings {direction,..Default::default()},&mut DeterministicShaper {em:1.}).unwrap();
        for level in [None,Some(0),Some(1)] {
            alloc::rc::Rc::make_mut(&mut p.core).bidi.levels=vec![Some(0),None,level,Some(1)];
            for cell in 0..3 {
                emit(&[4,cell as u32,hidden_piece(p.as_ref(),cell,0,3) as u32,
                    p.spaced_hyphen(0,3).map_or(u32::MAX,|h|h.cell as u32),mode as u32,
                    p.bidi.level(cell.wrapping_sub(1)).unwrap_or(255) as u32,
                    p.bidi.level(cell+1).unwrap_or(255) as u32]);
            }
            for following in [Following::TrailingItem,Following::Hidden] {
                let h=SpacedHyphen{cell:1,end:3,width:1.0078125,glyphs:shaping::empty_run(FontId(0)),following};
                for available in [0.,1.,2.-FIT_ALLOWANCE,2.] {
                    let ext=h.selection_extension(p.as_ref(),0,1.,available);
                    let mut row=vec![5,following as u32,ext.is_some() as u32,
                        p.base_at(1) as u32,level.unwrap_or(255) as u32];
                    row.extend(ext.map_or([0;4],|(e,g)|[e.source.start as u32,e.source.end as u32,
                        e.advance.raw()as u32,g.raw()as u32]));
                    for v in [available,p.prefix[2],p.prefix[3]] {
                        row.extend([v.to_bits()as u32,(v.to_bits()>>32)as u32]);
                    }
                    row.extend([p.flow.source_start(0) as u32,p.flow.source_end(2) as u32]);
                    emit(&row);
                }
            }
        }
    }
}
