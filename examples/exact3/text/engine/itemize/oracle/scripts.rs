let mut inputs:Vec<String>=["","a","()","{[א}]a","a(א)א","a「、あ」","ー、アあ","a（、一ー）あ(、)","😀aא(ب[[)"] .iter().map(|s|s.to_string()).collect();
for n in [255,256,257,258] {inputs.push(format!("a{{{}א}}","(".repeat(n)));inputs.push(format!("a{}א","(".repeat(n)));}
let mut seed=73u32;
let alphabet: Vec<_>="(a{א)][]{}《》اαー、आあア".chars().collect();
for n in 1..55 {
 inputs.push((0..n).map(|_|{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);alphabet[seed as usize%alphabet.len()]}).collect());
}
for text in inputs {
 let flow=crate::whitespace::phase_one(&crate::items::Items::plain(&text),&[TextStyle::default()]);
 let mut w=crate::work::Work::default();
 w.can_wait_for_shaping=true;
 let (out,committed)=crate::work::finish(scripts(&flow,&mut w));
 let mut left=1;
 while !w.due(){left+=1}
 let mut row=vec![0,committed as u32,256-left];
 for (i,c) in flow.cells.iter().enumerate(){
  row.extend([c.ch() as u32,flow.byte(i+1) as u32,out[i] as u32]);
 }
 emit(&row);
}
for (s,bounds) in [("aé😃",vec![0,1,3,7]),("áb",vec![0,3,4]),("👩‍🎨a",vec![0,11,12]),("abc",vec![0,1,2,3])]{
 for &at in &bounds[..bounds.len()-1] {
  for limit in 0..=s.len()+1 {
   let bytes:Vec<_>=bounds.iter().map(|b|b+13).collect();
   let (end,next)=te_window(s,at,limit,Some((bytes.clone(),13))).unwrap_or((0,0));
   let mut row=vec![1,at as u32,s.len() as u32,limit as u32,s[at..].chars().next().unwrap().len_utf8() as u32,end as u32,next as u32];
   row.extend(bytes.into_iter().map(|n|n as u32));emit(&row);
  }
 }
}
