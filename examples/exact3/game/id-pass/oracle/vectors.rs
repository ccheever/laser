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
    more();
    let mut seed=71u32;
    for x in [0,1,2,10,11,12,255,256,65535,MAX_OBJECT_ID,MAX_OBJECT_ID+1,0xff000000,0x80000001,u32::MAX]
        .into_iter().chain((0..16).map(|_|{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed})) {
        println!("idp_encode_id({x})=={}",encode(x));
        println!("idp_decode_id({x})=={}",decode(x));
        if let Ok(p)=encode_id(x){println!("idp_decode_id({})=={}",u32::from_le_bytes(p),x);}
    }
}

include!(concat!(env!("S"),"/fixtures.rs"));
fn record(scene:&IdScene){
    let mut t=ProducerIdTable::new();
    t.reserve_producer("mesh",1,16).unwrap();
    for i in 1..=16 {t.register("mesh",Owner::Entity(entity(i)),true).unwrap();}
    let buf=rasterize_geometry_id(scene).unwrap();
    let mut data=Vec::new();
    for item in &scene.items {
        for v in [item.id,item.vertices.len() as u32,item.indices.len() as u32] {data.extend(v.to_le_bytes());}
        for x in item.mvp.iter().flatten(){data.extend(x.to_le_bytes());}
        for v in &item.vertices {for x in v.position.into_iter().chain(v.uv){data.extend(x.to_le_bytes());}}
        for i in &item.indices {data.extend(i.to_le_bytes());}
        if let Some(m)=&item.alpha_mask {
            data.extend(m.width.to_le_bytes());data.extend(m.height.to_le_bytes());
            data.push(m.cutoff);data.extend_from_slice(&m.alpha);
        }else{data.extend([0;9]);}
    }
    let mut hash=0u32;
    for y in 0..scene.height {for x in 0..scene.width {
        let id=buf.pick(x,y,&t).unwrap().map_or(0,|h|h.id);
        hash=hash.wrapping_mul(16777619)^id;
    }}
    let raw:String=data.iter().map(|x|format!("\\x{x:02x}")).collect();
    println!("idp_fixture(data: b\"{raw}\", side: {}, items: {}, expected: {hash})",scene.width,scene.items.len());
}
fn more(){
    fixtures();
    let mut t=ProducerIdTable::new();
    for (base,cap) in [(1,10),(5,10),(11,1),(0,1),(1,0),(u32::MAX,1),(MAX_OBJECT_ID,2)]{
        let mut t=ProducerIdTable::new();
        t.reserve_producer("a",1,10).unwrap();
        let code=match t.reserve_producer("b",base,cap){
            Ok(())=>0u64,Err(IdError::ZeroId)=>1<<32,Err(IdError::IdOverflow(n))=>2<<32|n as u64,
            Err(IdError::OverlappingBase{base,..})=>6<<32|base as u64,_=>unreachable!()
        };
        println!("idp_range(base: {base}, size: {cap})=={code}");
    }
    t.reserve_producer("sprites",1,100).unwrap();
    for i in 1..=2 {t.register("sprites",Owner::Entity(entity(i)),true).unwrap();}
    let mut rgba=vec![0;64];
    for (x,y,id) in [(0,0,1),(1,0,1),(1,1,1),(3,3,2)]{
        let off=(y*4+x)*4;rgba[off..off+4].copy_from_slice(&encode_id(id).unwrap());
    }
    let b=IdBuffer::from_rgba8(4,4,rgba.clone()).unwrap();
    let raw:String=rgba.iter().map(|x|format!("\\x{x:02x}")).collect();
    let c=b.coverage(&t).unwrap();
    println!("idp_counts(data: b\"{raw}\", first: {}, second: {}, right: {})",c[0].1.visible_pixels,c[1].1.visible_pixels,c[0].1.bounds[2]);
}
