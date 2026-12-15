use exact_game_physics_core::*;
use exact_game_data::{encode,Reader,DecodeError};
fn raw(x:&[u8])->String{x.iter().map(|b|format!("\\x{b:02x}")).collect()}
fn capture(src:&[u8]){
    let mut r=Reader::new(src);
    let (code,at,o)=match read_saved(&mut r){
        Ok(o)=>(0,0,o),
        Err(DecodeError::End{at})=>(1,at,Owed::default()),
        Err(DecodeError::Invalid{at,what})=>(match what{
            "a bool"=>2,"a count within the bytes"=>3,"a physics layout version this reader knows"=>4,_=>panic!("{what}")},at,Owed::default()),
        _=>unreachable!()
    };
    let saved=if o==Owed::default(){vec![]}else{encode(&o)};
    println!("pc_owed_test(src: b\"{}\", code: {code}, at: {at}, pos: {}, saved: b\"{}\", header: {}, retained: {})",raw(src),r.position(),raw(&saved),std::mem::size_of::<Owed>(),o.retained());
}
pub fn cases(){
    for o in [Owed::default(),Owed{fresh:true,..Owed::default()},Owed{fresh:false,edited:vec![0,1,u32::MAX],targeted:vec![4,6]},Owed{fresh:true,edited:vec![],targeted:vec![0,0]}]{
        let mut b=encode(&o);
        for n in 0..=b.len(){capture(&b[..n]);}
        b.extend([9,9,9]);capture(&b);
    }
    for b in [&[255,1,0,0,0][..],&[255,2,0,0,0],&[255],&[2],&[0,255,255,255,255]]{capture(b);}
    let a=WorkCell::default();
    let b=WorkCell::default();
    a.bump(|w|w.active_gathers+=3);
    println!("pc_work_test(amount: 3, a: {}, b: {}, reset: {})",a.take().active_gathers,b.take().active_gathers,a.take().active_gathers);
}
