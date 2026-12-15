for wrap in [OverflowWrap::Normal,OverflowWrap::Anywhere]{
 for word in [WordBreak::Normal,WordBreak::BreakWord]{
 let s=TextStyle{overflow_wrap:wrap,word_break:word,..TextStyle::default()};
 let p=Prepared::prepare(&Items::plain("ab"),&[s],Settings::default(),&mut DeterministicShaper::default(),None).unwrap();
 for filter in [BreakFilter::Layout,BreakFilter::MaxContent,BreakFilter::MinContent]{
 for kind in [BreakKind::Soft,BreakKind::Forced,BreakKind::Emergency,BreakKind::End]{
  let result=p.filter_break(BreakPoint::new(1,kind),filter);
  emit(&[0,kind as u32,filter as u32,(wrap==OverflowWrap::Anywhere)as u32,(word==WordBreak::BreakWord)as u32,result.map_or(4,|b|b.kind as u32)]);
 }
 }
 }
}
for white_space in [WhiteSpace::Normal,WhiteSpace::Pre,WhiteSpace::PreLine,WhiteSpace::PreWrap,WhiteSpace::BreakSpaces]{
 for mode in 0..7{
 let mut items=Items::plain("  a b  \n\t");
 if mode>0 {items.push(ItemKind::EmptyInline{decorated:mode==2},10..10,0);}
 if mode>2 {items.push(ItemKind::ForcedBreak,11..12,0);}
 if mode==4{items.push_text(" a ",12,0);}
 if mode==6{items.push_text("a ",12,0);}
 if mode>=5{items.push(ItemKind::AtomicInline{node:NodeKey::default(),width:LayoutUnit::ZERO,height:LayoutUnit::ZERO,baseline:LayoutUnit::ZERO,vertical_align:VerticalAlign::Baseline,out_of_flow:true},12..12,0);}
 let s=TextStyle{white_space,..TextStyle::default()};
 let p=Prepared::prepare(&items,&[s],Settings::default(),&mut DeterministicShaper::default(),None).unwrap();
 let flow=&p.flow;
 let mut row=vec![1,flow.cells.len()as u32,whitespace::collapses(white_space) as u32,whitespace::phase_two(white_space)as u32];
 for (i,c) in flow.cells.iter().enumerate(){
 let ew=p.edge_width_at(i);
 let f=c.is_place()as u32+2*c.is_forced_break()as u32+4*c.is_empty_inline()as u32+8*c.is_undecorated_empty()as u32+16*(!flow.source(i).is_empty())as u32+32*(flow.opening_decorations_at(c.byte()).last()==Some(false))as u32+64*((0.,0.)!=ew)as u32;
 row.extend([c.ch()as u32,f,p.trim_start_at(i)as u32,p.trim_end_at(i+1)as u32,p.before_ending_places(0,i+1)as u32]);
 }
 emit(&row);
 }
}
