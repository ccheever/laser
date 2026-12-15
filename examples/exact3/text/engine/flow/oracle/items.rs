fn item_cases() {
    let mut data=vec![];
    let mut seed=0xabc001u32;
    let mut inputs=vec!["".to_owned(), "a😀z".into(), "a\r\n\t\u{b}\u{c}\u{85}\u{ad}\u{2028}\u{2029}".into(),
        "x\u{200e}\u{200f}\u{61c}\u{202a}\u{202e}\u{2066}\u{2069}y".into(),
        format!("{}\n{}", "a".repeat(255), "b".repeat(256))];
    let alphabet=['a','文','🦀','\u{200d}','\u{200e}','\u{200f}','\u{202a}','\u{202c}','\u{2068}',
        '\r','\n','\u{ad}','\t','\u{b}','\u{c}','\u{85}','\u{2028}','\u{2029}','\u{10ffff}'];
    for n in 1..=64 {
        let mut input=String::new();
        for _ in 0..n%31 {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            input.push(alphabet[seed as usize%alphabet.len()]);
        }
        inputs.push(input);
    }
    for text in inputs {
        let mut items=Items::default();
        items.push_text(&text, 17, 3);
        let mut row=vec![];
        words(&mut row,&[text.len() as u32,items.items().len() as u32]);
        row.extend(text.as_bytes());
        for it in items.items() {
            use ItemKind::*;
            let (kind,cp)=match it.kind {
                Text=>(0,0),ForcedBreak=>(5,0),Tab=>(6,0),SoftHyphen=>(7,0),BidiControl(cp)=>(8,cp as u32),
                _=>unreachable!()
            };
            words(&mut row,&[kind,cp,it.bytes.start as u32,it.bytes.end as u32,it.source.start as u32,
                              it.source.end as u32,it.style as u32,it.kind.glyphless_interval() as u32]);
        }
        for byte in 0..=text.len()+1 {
            words(&mut row,&[items.utf16_offset(byte).map_or(u32::MAX,|x|x as u32)]);
        }
        words(&mut data,&[row.len() as u32]);
        data.extend(row);
    }
    std::fs::write("items.bin", data).unwrap();
    let mut cells=vec![];
    let mut input=Items::plain("abc\u{202a}\u{200e}\u{200f}\u{61c}\n\u{ad}\t");
    let text=TextStyle { white_space: WhiteSpace::Pre, ..Default::default() };
    for decorated in [false,true] {input.push(ItemKind::EmptyInline {decorated},1..1,0);}
    for v in [input,box_items(false,false),box_items(true,true)] {
        let f=phase::phase_one(&v,&[text.clone(),text.clone()]);
        for (i,c) in f.cells.iter().enumerate() {
            let tag=match f.cell_kind(i) {
                ItemKind::Text=>0, ItemKind::ForcedBreak=>1, ItemKind::Tab=>2, ItemKind::SoftHyphen=>3,
                ItemKind::EmptyInline {decorated}=>4+decorated as u32, ItemKind::BidiControl(_)=>6,
                ItemKind::AtomicInline {out_of_flow,..}=>7+out_of_flow as u32,_=>unreachable!()
            };
            words(&mut cells,&[c.ch() as u32 | tag<<24,c.ch() as u32]);
            for b in [c.is_text(),c.is_forced_break(),c.is_tab(),c.is_soft_hyphen(),c.is_empty_inline(),
                      c.is_undecorated_empty(),c.is_bidi_control(),c.is_atomic(),c.is_place(),
                      c.is_outside_line_breaking(),c.is_glyphless_interval()] {cells.push(b as u8);}
        }
    }
    std::fs::write("cells.bin", cells).unwrap();
    let mut pushes=vec![];
    for kind in [ItemKind::EmptyInline { decorated:true }, ItemKind::AtomicInline {node:NodeKey::default(),
        width:LayoutUnit::ZERO,height:LayoutUnit::ZERO,baseline:LayoutUnit::ZERO,
        vertical_align:Default::default(),out_of_flow:true},ItemKind::ForcedBreak, ItemKind::Tab, ItemKind::SoftHyphen,
        ItemKind::BidiControl('\u{2066}')] {
        let mut v=Items::default();
        v.push(kind, 0..0, 0);
        words(&mut pushes,&[v.text().chars().next().unwrap() as u32]);
    }
    std::fs::write("pushes.bin",pushes).unwrap();
}
