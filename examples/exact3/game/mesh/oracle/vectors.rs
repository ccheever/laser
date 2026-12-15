#![allow(dead_code,unused_imports)]
include!(env!("MODELS"));
mod refusal{include!(env!("REFUSAL"));}
fn emit(name:&str,n:usize,v:&[u8]){
 println!("{name} {n} {}",v.iter().map(|b|format!("{b:02x}")).collect::<String>());
}
fn main(){
 std::panic::set_hook(Box::new(|_|{}));
 let mut data=vec![];
 let mut n=0;
 let mut case=|model:Model|{
    let original=model.clone();
    let result=std::panic::catch_unwind(||Meshes::new().model(model));
    let code=match result{
        Ok(_)=>0,
        Err(e)=>{
            let reason=e.downcast_ref::<String>().unwrap();
            if reason.contains("index past"){2}
            else if reason.contains("has from 1"){3}
            else if reason.contains("whole triangles"){4}
            else{panic!()}
        }
    };
    data.push(code);
    for value in [original.vertices.len(),original.indices.len(),original.parts.len()]{data.extend((value as u32).to_le_bytes());}
    for v in original.indices{data.extend(v.to_le_bytes());}
    for part in original.parts{data.extend(part.indices.start.to_le_bytes());data.extend(part.indices.end.to_le_bytes());}
    n+=1;
 };
 for model in models(){case(model);}
 let mut a=models()[0].clone();a.indices[4]=12;case(a);
 for r in [12..24,12..15,12..16,12..12,12..17,15..12]{
    let mut m=models()[0].clone();m.parts[2].indices=r;case(m);
 }
 for n in [0,1,256,257]{let mut m=models()[1].clone();m.parts.resize(n,m.parts[0].clone());case(m);}
 let mut seed=2026u32;
 for _ in 0..32{
    seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
    let mut m=models()[1].clone();m.indices[0]=seed%7;case(m);
 }
 emit("gmsh_models",n,&data);
 use exact_game_core::data::refusal::{Argument,Refusal};
 let mut data=vec![];
 for count in [65536,65537]{
    let e=std::panic::catch_unwind(||refusal::model_limit(count,65536)).unwrap_err();
    let r=e.downcast_ref::<Refusal>().unwrap();
    data.extend(r.code[1..].parse::<u32>().unwrap().to_le_bytes());
    for x in &r.arguments{let Argument::Unsigned(v)=x else{panic!()};data.extend(v.to_le_bytes());}
 }
 emit("gmsh_limit",2,&data);
}
