for s in ["","abc","xé😃"]{
 for a in 0..=s.len()+1{
 for b in 0..=s.len()+1{
 for epoch in [1u64,2,3]{
 let mut sh=DeterministicShaper::default();
 let mut p=ParagraphState::new(s.into(),TextStyle::default(),Settings::default(),Epoch(2),&mut sh,None).unwrap();
 let e=EditReceipt{range:a..b,new_text:"z".into(),epoch:Epoch(epoch)};
 let code=match p.apply(e,&mut sh,None){Ok(_)=>0,Err(EditError::StaleEpoch)=>1,Err(EditError::InvalidRange)=>2,Err(_)=>unreachable!()};
 if code!=0 {assert_eq!(p.text(),s);assert_eq!(p.epoch(),Epoch(2));}
 let mut row=vec![0,a as u32,b as u32,epoch as u32,code];row.extend(s.bytes().map(u32::from));emit(&row);
 }
 }
 }
}
for n in [0usize,1,2,3,4,9,17,255,256]{
 for start in [0,n/2,n]{
 for suffix in [start,start+(n-start)/2,n]{
 for flags in 0..4{
 let next=te_span(start,suffix,n,flags&1!=0,flags&2!=0);
 for j in [start,start+1,next.saturating_sub(1),next]{
 emit(&[1,start as u32,suffix as u32,n as u32,flags,next as u32,j as u32,te_inside(start,next,j)as u32]);
 }
 }
 }
 }
}
for n in [0usize,1,2,256,1<<32,usize::MAX]{
 for d in [isize::MIN,-257,-1,0,1,257,isize::MAX]{
 let v=n.checked_add_signed(d);
 if let Some(m)=v{assert_eq!(shifted(n,d),m);}
 let mut row=vec![2,v.is_some()as u32];for value in [n,d as usize,v.unwrap_or_default()]{row.extend([value as u32,(value>>32)as u32]);}emit(&row);
 }
}
let mut seed=29u32;
let mut next=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed as usize};
let tokens=["", "é", "א ", "a\tb", "🇦🇧", "e\u{301}", "\n", "abc", "\u{2068}"];
for _ in 0..192 {
    let s=tokens[next()%tokens.len()];
    let insert=tokens[next()%tokens.len()];
    let a=next()%(s.len()+2);
    let b=next()%(s.len()+2);
    let mut sh=DeterministicShaper::default();
    let mut p=ParagraphState::new(s.into(),TextStyle::default(),Settings::default(),Epoch(0),&mut sh,None).unwrap();
    let ok=p.apply(EditReceipt{range:a..b,new_text:insert.into(),epoch:Epoch(1)},&mut sh,None).is_ok();
    let mut row=vec![3,a as u32,b as u32,s.len() as u32,insert.len() as u32,ok as u32];
    row.extend(s.bytes().chain(insert.bytes()).chain(p.text().bytes()).map(u32::from));
    emit(&row);
}
