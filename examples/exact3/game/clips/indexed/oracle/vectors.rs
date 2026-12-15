mod fixture {include!(env!("FIXTURE"));}
use exact_game_asset::{animation::AnimatedModel,Refused};
use exact_game_clips_indexed::*;
fn emit(tag:&str,n:usize,v:&[u8]){
 println!("{tag} {n} {}",v.iter().map(|b|format!("{b:02x}")).collect::<String>());
}
fn status<T>(r:Result<T,Refused>)->u32{
 match r{Ok(_)=>0,Err(Refused::Unlike)=>1,Err(Refused::Field)=>2,Err(Refused::Index)=>3,_=>panic!()}
}
fn main(){
 let (bytes,_)=fixture::make(1,1);
 let model=AnimatedModel::read(&bytes).unwrap();
 let clip=model.clip(0).unwrap();
 let mut v=vec![];
 let mut seed=0x5eedu32;
 for i in 0..48{
    let id=clip.id^u64::from(i%7==0);
    let len=clip.length+u32::from(i%5==0);
    seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
    let w=[-1.0,0.0,-0.0,f32::INFINITY,f32::NAN,1.0].get(i).copied().unwrap_or(f32::from_bits(seed));
    v.extend(clip.id.to_le_bytes());v.extend(clip.length.to_le_bytes());
    v.extend(id.to_le_bytes());v.extend(len.to_le_bytes());v.extend(w.to_le_bytes());
    v.extend(status(InPlay::paired(clip,id,len,0,w)).to_le_bytes());
 }
 emit("gci_pair",v.len()/32,&v);
}
