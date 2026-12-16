for text in ["","x","one two three four five","a\nbb\nc","א abc א","a\u{ad}  b c","a\tb c","foo bar abcdefghijk"]{
 for wrap in [OverflowWrap::Normal,OverflowWrap::Anywhere]{
 let mut sh=DeterministicShaper{em:9.};
 let p=Prepared::prepare(&Items::plain(text),&[TextStyle{overflow_wrap:wrap,white_space:WhiteSpace::PreWrap,..Default::default()}],Settings::default(),&mut sh,None).unwrap();
 if !p.flow.cells.is_empty(){
 for width in [0.,1.,10.,19.,32.,200.]{
 TE_ACTIONS.with_borrow_mut(|v|v.clear());
 let s=scan_summary(p.as_ref(),0,0.,width);
 let mut row=vec![0,u32::try_from(s.last_idx).unwrap(),u32::try_from(s.last_end).unwrap(),s.last_used.to_bits()as u32,(s.last_used.to_bits()>>32)as u32,u32::try_from(s.choice_count).unwrap(),s.has_earlier as u32,s.wrap_newline as u32];
 TE_ACTIONS.with_borrow(|v|row.extend_from_slice(v));emit(&row);
 }
 }
 for (max,step) in [(-1,0),(0,-3),(1,1),(32,1),(8192,0),(8192,-1),(64,64),(1024,1),(2048,7),(8192,1024),(34000,1),(i32::MAX,1)]{
 for use_shaper in [false,true]{
 TE_PROBES.with_borrow_mut(|v|v.clear());
 let result=p.tight_width_exact(LayoutUnit::from_raw(max),LayoutUnit::from_raw(step),if use_shaper{Some(&mut sh)}else{None});
 let mut row=vec![1,max as u32,step as u32,p.flow.cells.is_empty()as u32,result.map_or(i32::MIN,|v|v.raw())as u32];
 TE_PROBES.with_borrow(|v|row.extend_from_slice(v));emit(&row);
 }
 }
 }
}
for used in [1e-7f64/64.,1e-7,0.,-0.,0.5,1.,1.0+1e-10,1.0+1e-8,9.0078125,9.0125,38.245]{
 for width in [0.,1.,used,used+1e-8,used+1e-6,used-1.,used+1.]{
 for f in 0..8{
 let ok=te_ulp(used,width,0,(f&1)as usize,1+((f>>1)&1)as usize,f&4!=0);
 let mut row=vec![2,f,ok as u32];
 for v in [used,width,libm::round(used*64.),(used*64.).round()]{row.extend([v.to_bits()as u32,(v.to_bits()>>32)as u32]);} emit(&row);
 }
 }
}
