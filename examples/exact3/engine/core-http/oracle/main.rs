use exact_core_http::Tokens;
use exact_core::CoreFault;
fn hex(b:&[u8])->String{b.iter().map(|v|format!("{v:02x}")).collect()}
fn main(){
 let mut cases=vec![br#""\uD83D\uDE80\n\"\\""#.to_vec(),b" \"hello\"".to_vec(),br#""\uDC00""#.to_vec(),b"\"\xff\"".to_vec(),br#""\uD83D\u0041""#.to_vec(),b"\"unfinished".to_vec(),br#""\u0061""#.to_vec(),b"\"nested\"".to_vec()];
 let mut seed=8991_u32;
 for i in 0..10{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);cases.push(format!("\"{}🚀\"","a".repeat(59+i)).into_bytes());cases.push(vec![34,(seed>>24)as u8,34]);}
 for input in cases{
  for limit in [8,100]{
   let mut bytes=input.iter().copied();
   let mut json=Tokens::new(&mut bytes,limit);
   let mut chunks=Vec::new();
   let r=json.string(|s|{chunks.push(s.len() as u8);chunks.extend(s.as_bytes());Ok(())});
   let code=match r {Ok(())=>1,Err(CoreFault::MalformedRecord)=>2,Err(CoreFault::BudgetExceeded)=>3,_=>panic!()};
   println!("string {limit} {} {code} {} {}",hex(&input),input.len()-bytes.len(),hex(&chunks));
  }
 }
}
