let kinds=[VerticalAlign::Baseline, VerticalAlign::Sub,VerticalAlign::Super,VerticalAlign::Top,
    VerticalAlign::TextTop,VerticalAlign::Middle,VerticalAlign::Bottom,VerticalAlign::TextBottom,
    VerticalAlign::Length(LengthValue::Px(-1.25)),VerticalAlign::Length(LengthValue::Percent(0.25))];
for (tag,kind) in kinds.into_iter().enumerate() {
    let mut items=Items::default();
    for index in 0..2 {
        items.push(ItemKind::InlineBoxStart{
            node:NodeKey{index,generation:0},direction:Direction::Ltr,continuation:false,
            padding_start:LayoutUnit::ZERO,border_start:LayoutUnit::ZERO,margin_start:LayoutUnit::ZERO,
            vertical_align:if index==0 {kind}else{VerticalAlign::Sub},paint_only:false
        },0..0,0);
    }
    items.push_text("xx",0,0);
    for index in (0..2).rev() {
        items.push(ItemKind::InlineBoxEnd{
            node:NodeKey{index,generation:0},padding_end:LayoutUnit::ZERO,
            border_end:LayoutUnit::ZERO,margin_end:LayoutUnit::ZERO
        },2..2,0);
    }
    let p=Prepared::new(&items,&[TextStyle::default()],Settings::default(),&mut DeterministicShaper{em:3.25}).unwrap();
    let p=p.as_ref();
    assert_eq!(p.flow.cells.len(),2);
    for (how,child) in kinds.into_iter().enumerate() {
        let mut a=Alignment::new(p,0..2);
        let mut slots=vec![Slot{measured:true,extent:Extent{above:9.,below:2.},align:child,line_height:12.5,..Default::default()};2];
        slots[1].extent=Extent{above:2.,below:9.};
        let mut steps=1;
        while !a.step(p,0,&mut slots){steps+=1;}
        let mut row=vec![tag as u32,how as u32,steps,a.shifted as u32];
        let mut values=vec![];
        for font in [p.strut,p.box_fonts()[0],p.box_fonts()[1]] {
            let e=extents(font,&p.styles[0]);
            values.extend([e.above,e.below,font.ascent.into(),font.descent.into(),font.x_height.into(),p.styles[0].font.size.into(),height(font,&p.styles[0])]);
        }
        values.extend([a.extent().above,a.extent().below,a.box_offset(0),a.box_offset(1),a.offset(slots[0].attachment),a.offset(slots[1].attachment)]);
        for v in values {row.extend([v.to_bits()as u32,(v.to_bits()>>32)as u32]);}
        emit(&row);
    }
}
