use exact_layout::{NodeKey,VerticalAlign,LayoutUnit,Direction,Epoch};
let zero=LayoutUnit::ZERO;
let marker=|tag:u32,index:usize| {
 let node=NodeKey{index:index as u32,generation:0};
 match tag{
  1=>Some(ItemKind::InlineBoxStart{node,direction:Direction::Ltr,continuation:false,padding_start:zero,border_start:zero,margin_start:zero,vertical_align:VerticalAlign::Baseline,paint_only:true}),
  2=>Some(ItemKind::InlineBoxEnd{node,padding_end:zero,border_end:zero,margin_end:zero}),
  3=>Some(ItemKind::Tab),
  _=>None
 }
};
let tag=|p:&Piece|match &p.marker{None=>0,Some(ItemKind::InlineBoxStart{..})=>1,Some(ItemKind::InlineBoxEnd{..})=>2,_=>3};
let mut docs=vec![vec![],vec![(0,3,0)],vec![(0,1,0),(1,2,3),(2,3,0)],vec![(0,0,1),(0,0,1),(0,3,0),(3,3,2),(3,3,2)]];
for n in 1..=4 {
 for mask in 0..1<<n{
 let mut v=vec![(0,1,0)];
 for i in 0..n{v.push((1,1,1+((mask>>i)&1)));}
 v.push((1,3,0));docs.push(v);
 }
}
for (k,doc) in docs.into_iter().enumerate(){
 let rich=StyledSource{pieces:doc.into_iter().enumerate().map(|(j,(a,b,t))|Piece{source:a..b,style:j+1,marker:marker(t,j)}).collect()};
 for (a,b,size) in [(1,1,2),(0,3,0),(0,0,1),(1,2,0),(0,1,3),(2,3,1),(3,3,2)]{
 if k>4 && a!=1{continue}
 let e=EditReceipt{range:a..b,new_text:"X".repeat(size),epoch:Epoch(1)};
 let mut out=rich.clone();out.apply(&e);
 let mut row=vec![0,a as u32,b as u32,size as u32,rich.pieces.len()as u32,out.pieces.len()as u32];
 for p in rich.pieces.iter().chain(&out.pieces){row.extend([p.source.start as u32,p.source.end as u32,p.style as u32,tag(p)]);}
 emit(&row);
 }
 for (a,b) in [(0,0),(0,1),(1,1),(1,2),(1,3),(2,3),(3,3),(0,3)]{
 TE_WINDOW.with_borrow_mut(|v|v.clear());
 rich.window(&mut Items::default(),"abc",a..b);
 let mut row=vec![1,a as u32,b as u32,3,rich.pieces.len()as u32];
 for p in &rich.pieces{row.extend([p.source.start as u32,p.source.end as u32,p.style as u32,tag(p)]);}
 TE_WINDOW.with_borrow(|v|row.extend_from_slice(v));emit(&row);
 }
}
