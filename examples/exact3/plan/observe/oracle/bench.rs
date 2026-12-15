use std::{hint::black_box,time::Instant};
fn sample(k:bool)->u128{
 let s="🚀 hello\n\"world\" \u{1f}";
 let mut out=String::with_capacity(128);
 let mut dst=[0;128];
 let start=Instant::now();
 for _ in 0..50000{
  out.clear();
  if k{
   let n=port::obs_quote(black_box(s.as_bytes()),&mut dst).unwrap();
   out.push_str(std::str::from_utf8(&dst[..n as usize]).unwrap());
  }else{exact_plan_observe::quote_json(black_box(s),&mut out)}
  black_box(&out);
 }
 let elapsed=start.elapsed().as_nanos();
 assert_eq!(out,"\"🚀 hello\\n\\\"world\\\" \\u001f\"");
 elapsed
}
fn main(){
 println!("round,rust_ns,k_ns,control_ns");
 for i in 0..17{
 let (a,b)=if i%2==0{(sample(false),sample(true))}else{let b=sample(true);(sample(false),b)};
 let c=sample(false);
 if i>=2{println!("{i},{a},{b},{c}")}
 }
}
