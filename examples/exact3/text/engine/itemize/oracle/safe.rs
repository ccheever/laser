for c in "abcا𞤀𐴀มܐᠠߊࡀꡀ𐫀𐮀𐼰𐽰".chars(){
 let s=exact_text_tables::script(c);
 let r=Run{script:s,bytes:0..1,font:exact_layout::FontId(0),level:exact_layout::BidiLevel(0),style:0};
 emit(&[0,s as u32,joining_run(&r) as u32]);
}
for cp in (0x1fff..=0x2070).chain([0xac,0xad,0xae,0xfefe,0xfeff,0xff00,0x61b,0x61c,0x61d]){
 emit(&[1,cp,hidden(char::from_u32(cp).unwrap()) as u32]);
}
for n in [0usize,1,2,63,64,65,127,128,129]{
 for mode in 0..5 {
  let b:Vec<_>=(0..n).map(|i|mode==1||mode==2&&i%3==1).collect();
  let c:Vec<_>=(0..n).map(|i|mode==2&&i%5==4).collect();
  let count=n+(mode==3) as usize;
  let safe=SafeBits::from_run(Some(&b),if mode==4{None}else{Some(&c)},count);
  let mut row=vec![2,count as u32,n as u32,(mode!=4)as u32,match safe{SafeBits::AllUnsafe=>0,SafeBits::AllSafe=>1,SafeBits::Inline(_)=>2,SafeBits::Heap(_)=>3}];
  for i in 0..n {row.push(b[i] as u32+2*c[i] as u32)}
  for i in 0..n+3 {row.push(safe.is_safe(i) as u32)}
  emit(&row);
 }
}
let cache=CachedRun{run:Run{script:exact_text_tables::Script::Latin,bytes:0..5,font:FontId(0),level:BidiLevel(0),style:0},glyphs:Box::default(),font:FontId(0),safe:SafeBits::AllUnsafe,clusters:None};
for bits in 0..64u32 {
    let range=(if bits&16!=0 {0}else{1})..(if bits&32!=0 {5}else{4});
    let join=if bits&1!=0 {Joining::WholeRun}else{Joining::VirtualJoiner};
    let edges=Edges{join_start:bits&2!=0,join_end:bits&4!=0,hyphen:bits&8!=0};
    let source=cache.line_source(&TextStyle::default(),range,join,edges,ShaperCapabilities{range_in_context:false,unsafe_to_break:false,unsafe_to_concat:false});
    let mode=match source{LineSource::Cached(_)=>0,LineSource::Shape(s) if (edges.join_start||edges.join_end)&&!s.edges.join_start&&!s.edges.join_end=>1,_=>2};
    emit(&[3,bits,mode]);
}
