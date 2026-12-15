use exact_game_id_pass::*;
fn encode(id:u32)->u64 {
    match encode_id(id) {
        Ok(p)=>u32::from_le_bytes(p) as u64,
        Err(IdError::ZeroId)=>1<<32,
        Err(IdError::IdOverflow(n))=>2<<32|n as u64,
        _=>unreachable!()
    }
}
fn decode(p:u32)->u64 {
    match decode_id(p.to_le_bytes()) {
        Ok(v)=>v.unwrap_or(0) as u64,
        Err(IdError::CorruptBackgroundAlpha)=>3<<32,
        Err(IdError::CorruptAlpha{id,alpha})=>4<<32|id as u64|(alpha as u64)<<24,
        Err(IdError::WhiteSentinel)=>5<<32,
        _=>unreachable!()
    }
}
fn main(){
    let mut seed=71u32;
    for x in [0,1,2,10,11,12,255,256,65535,MAX_OBJECT_ID,MAX_OBJECT_ID+1,0xff000000,0x80000001,u32::MAX]
        .into_iter().chain((0..16).map(|_|{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed})) {
        println!("idp_encode_id({x})=={}",encode(x));
        println!("idp_decode_id({x})=={}",decode(x));
        if let Ok(p)=encode_id(x){println!("idp_decode_id({})=={}",u32::from_le_bytes(p),x);}
    }
}
