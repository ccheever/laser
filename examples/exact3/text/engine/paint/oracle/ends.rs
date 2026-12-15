for white_space in [WhiteSpace::Normal,WhiteSpace::PreWrap,WhiteSpace::BreakSpaces]{
 for text in [""," ","a b","a ","a\u{ad}","א\u{ad}"," א "]{
 for count in [0usize,1,2,4]{
 let mut items=Items::plain(text);
 for i in 0..count{
 let at=text.len()+2*i;
 items.push(ItemKind::AtomicInline{node:NodeKey{index:i as u32,generation:0},width:LayoutUnit::ZERO,height:LayoutUnit::ZERO,baseline:LayoutUnit::ZERO,vertical_align:VerticalAlign::Baseline,out_of_flow:true},at..at+1,0);
 if i%2==1 {items.push_text(" ",at+1,0);}
 }
 items.push_text("z",text.len()+2*count,0);
 let p=Prepared::prepare(&items,&[TextStyle{white_space,..Default::default()}],Settings{direction:if text.contains('א'){Direction::Rtl}else{Direction::Ltr},..Settings::default()},&mut DeterministicShaper::default(),None).unwrap();
 for end in [p.flow.cells.len()-1,p.flow.cells.len()]{
 let b=BreakPoint::new(p.flow.byte(end),BreakKind::Soft);
 let mut j=PaintJob::new(p.as_ref(),0,b,LayoutUnit::ZERO,0.,100.);
 let mut row=vec![end as u32,j.first as u32,j.fit_end as u32,j.space as u32,p.flow.has_place as u32,p.flow.has_paint_positions as u32,(end==p.flow.cells.len())as u32,p.base_at(0)as u32,(white_space==WhiteSpace::BreakSpaces)as u32];
 let mut yielded=0;
 while j.find_ends(p.as_ref()){yielded+=1;}
 row.extend([j.fit_end as u32,j.places as u32,j.space as u32,j.hyphen_end.map_or(0,|b|p.flow.index(b)as u32),j.skipped_space as u32,yielded]);
 row.extend(j.end_reads.map(|v|v as u32));
 for (i,c) in p.flow.cells[..end].iter().enumerate(){row.extend([c.ch()as u32,c.is_place()as u32,c.is_outside_line_breaking()as u32,p.trim_end_at(i+1)as u32]);}
 emit(&row);
 }
 }
 }
}
