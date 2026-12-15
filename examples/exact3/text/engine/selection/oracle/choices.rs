for len in 0..=4 {
 for n in 0..=4{
 for limit in [0,2,3,4]{
 for mut bits in 0..4usize.pow(len){
 let v:Vec<_>=(0..len).map(|_|{let i=bits%4;bits/=4;i}).collect();
 let mut row=vec![n as u32,limit as u32,te_choice(&v,n,limit)as u32];row.extend(v.into_iter().map(|i|i as u32));emit(&row);
 }
 }
 }
}
for kind in [BreakKind::Soft,BreakKind::Forced,BreakKind::Emergency,BreakKind::End]{
 for a in [false,true]{for g in [false,true]{
 emit(&[99,kind as u32,a as u32,g as u32,te_allow(BreakPoint::new(1,kind),a,g)]);
 }}
}
