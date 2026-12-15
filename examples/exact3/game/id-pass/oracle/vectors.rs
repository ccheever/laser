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
    more();frame_vectors();owners();errors();predicate();audit_vectors();scene_wire();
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
    // A finite dot product input can overflow w while x, y and z project normally.
    let mut mvp=IDENTITY;
    mvp[3][2]=0.5;
    mvp[2][2]=0.0;
    mvp[2][3]=1e38;
    let vertices=[[0.,0.,10.],[-1.,-1.,0.],[1.,-1.,0.]].map(|position|IdVertex{position,uv:[0.;2]}).to_vec();
    let item=IdDrawItem{id:7,mvp,vertices,indices:vec![0,1,2],alpha_mask:None};
    let scene=IdScene{width:8,height:8,items:vec![item]};
    let mut table=ProducerIdTable::new();
    table.reserve_producer("overflow",7,1).unwrap();
    table.register("overflow",Owner::Entity(entity(7)),true).unwrap();
    let buf=rasterize_geometry_id(&scene).unwrap();
    assert_eq!(buf.coverage(&table).unwrap()[0].1.visible_pixels,20);
    record(&scene);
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
fn frame_vectors(){
    use exact_gpu_device::{Command,Handle};
    use exact_gpu_device::{encode,Frame};
    let literal=|bytes:&[u8]|bytes.iter().map(|b|format!("\\x{b:02x}")).collect::<String>();
    for n in [0,1,2,9] {
        let draws=vec![Command::EndRenderPass;n];
        let bytes=vec![42,0,255,13,8];
        let src=encode(&Frame{commands:draws.clone(),bytes:bytes.clone()});
        let spec=IdTargetSpec{width:4001,height:197,texture:Handle::new(23,83),view:Handle::new(1050,42),readback_id:u64::MAX-42};
        let frame=build_id_readback_frame(spec,draws,bytes);
        println!("idp_frame_order(draws: b\"{}\", expected: b\"{}\")",literal(&src),literal(&encode(&frame)));
    }
    let (v,i)=quad(-1.0,-1.0,1.0,1.0,0.9);
    for masked in [false,true] {
        let item=IdDrawItem{id:7,mvp:IDENTITY,vertices:v.clone(),indices:i.clone(),
            alpha_mask:masked.then(||IdAlphaMask{width:2,height:2,alpha:vec![0,255,255,255],cutoff:128})};
        let scene=IdScene{width:16,height:16,items:vec![item]};
        for baked in [false,true]{
            let frame=build_geometry_id_frame_with_shader(&scene,0,1,99,baked.then_some(exact_gpu_device::ShaderKey([0x42;32]))).unwrap();
            let end=frame.bytes.len()-96-80-24-if masked{4}else{0};
            let h=frame.bytes[..end].iter().fold(0u32,|h,b|h.wrapping_mul(16777619)^u32::from(*b));
            println!("idp_frame_vector(masked: {masked}, baked: {baked}, commands: {}, bytes: {}, header: {h})",frame.commands.len(),frame.bytes.len());
        }
    }
    for (w,h,stride,size) in [(1,1,4,4),(2,2,12,24),(0,4,5,10),(2,2,7,32),(4,3,16,47),(1,2,usize::MAX,0)] {
        let code=match IdBuffer::from_strided(w,h,stride,&vec![0;size]){
            Ok(_)=>0,Err(IdError::InvalidDimensions{..})=>1,Err(IdError::StrideTooSmall{..})=>2,
            Err(IdError::ByteLengthMismatch{..})=>3,_=>unreachable!()
        };
        println!("idp_size_case(w: {w}, h: {h}, stride: {stride}, size: {size})=={code}");
    }
}

fn owners(){
    let target=OwnerRef::Instance{scope:(4,8),key:b"ab"};
    for (scope,s) in [((4,8),"ab"),((4,8),"a"),((4,8),"ac"),((4,7),"ab"),((3,8),"ab")] {
        let owner=Owner::Instance{scope,key:s.as_bytes().into()};
        println!("idp_matches(kind: 1, a: 4, b: 8, key: b\"ab\", other: 1, x: {}, y: {}, bytes: b\"{s}\")=={}",scope.0,scope.1,target.matches(&owner));
    }
    let mut t=ProducerIdTable::new();
    t.reserve_producer("a",33,2).unwrap();
    for (j,(s,opaque)) in [("b",true),("a",true),("a",false),("a",false)].into_iter().enumerate(){
        let id=t.register(s,Owner::Entity(entity(42)),opaque).unwrap_or(0);
        println!("idp_credit(step: {j}, id: {id}, translucent: {})",t.has_translucent(|_|true));
    }
}

fn errors(){
    for pixel in [0x01000007u32,0x80ffffff,0xfe572146,0x00123456] {
        let Err(IdError::CorruptAlpha{id,alpha})=decode_id(pixel.to_le_bytes()) else {panic!()};
        println!("idp_alpha_payload(pixel: {pixel}, id: {id}, alpha: {alpha})");
    }
    for code in [3,4,5,6,7,9] {
        let (vertices,indices)=quad(-1.0,-1.0,1.0,1.0,0.9);
        let mut item=IdDrawItem{id:1,mvp:IDENTITY,vertices,indices,alpha_mask:None};
        match code {
            3=>{item.indices.pop();}
            4=>item.indices[0]=u32::MAX,
            5=>item.vertices[0].position[0]=f32::NAN,
            6=>item.mvp[0][0]=f32::INFINITY,
            _=>item.alpha_mask=Some(IdAlphaMask{width:if code==7 {0}else{1},height:2,alpha:vec![],cutoff:0})
        }
        let scene=IdScene{width:1,height:1,items:vec![item]};
        let Err(IdError::InvalidGeometry(msg))=scene.validate() else {panic!()};
        println!("idp_message_vector(code: {code}, expected: b\"{msg}\")");
    }
}

fn predicate(){
    use std::cell::Cell;
    for accept in [0,1,2,3] {
        let mut t=ProducerIdTable::new();
        t.reserve_producer("œ",4,3).unwrap();
        for i in 1..=3 {t.register("œ",Owner::Entity(entity(i)),i==2).unwrap();}
        let Err(IdError::RangeExhausted{producer})=t.register("œ",Owner::Entity(entity(4)),true) else {panic!()};
        let calls=Cell::new(0);
        let matched=t.has_translucent(|o|{calls.set(calls.get()+1);*o==Owner::Entity(entity(accept))});
        println!("idp_predicate_case(accept: {accept}, calls: {}, size: {}, matched: {matched})",calls.get(),producer.len());
    }
}

fn audit_vectors(){
    let (vertices,indices)=quad(-1.0,-1.0,1.0,1.0,0.5);
    let mut t=ProducerIdTable::new();
    t.reserve_producer("a",1,2).unwrap();
    for i in 1..=2 {t.register("a",Owner::Entity(entity(i)),true).unwrap();}
    for empty in [false,true] {
        let item=IdDrawItem{id:1,mvp:IDENTITY,vertices:vertices.clone(),indices:if empty {vec![]}else{indices.clone()},alpha_mask:None};
        let scene=IdScene{width:2,height:2,items:vec![item]};
        for id in [0,1,2] {
            let p=if id==0 {[0;4]} else {encode_id(id).unwrap()};
            let front=IdBuffer::from_rgba8(2,2,p.repeat(4)).unwrap();
            let v=audit_geometry_visibility(&scene,&front,&t,OwnerRef::Entity(entity(1))).unwrap();
            let (tag,total)=match v {
                ExactVisibility::OffScreen=>(1,0),
                ExactVisibility::Visible{total_pixels,..}=>(2,total_pixels),
                ExactVisibility::OccludedBy{..}=>(4,if empty {0}else{4}),
                _=>unreachable!()
            };
            println!("idp_audit_vector(slot: {id}, empty: {empty}, tag: {tag}, total: {total})");
        }
    }
}

fn scene_wire(){
    fn escaped(v:&[u8])->String {v.iter().map(|b|format!("\\x{b:02x}")).collect()}
    for n in [0,1,2,3] {for baked in [false,true] {
        let (vertices,indices)=quad(-1.0,-1.0,1.0,1.0,0.9);
        let mut scene=IdScene{width:319,height:161,items:vec![]};
        let mut matrix=IDENTITY;
        matrix[1][2]=-0.0;
        let words=matrix.iter().flatten().copied().chain(vertices.iter().flat_map(|v|v.position.into_iter().chain(v.uv)))
            .map(f32::to_bits).chain(indices.iter().copied()).flat_map(u32::to_le_bytes).collect::<Vec<_>>();
        for j in 0..n {
            let mask=(j!=1).then(||IdAlphaMask{width:3,height:2,alpha:vec![0,1,3,7,128,255],cutoff:133});
            scene.items.push(IdDrawItem{id:0x1200fe+j,mvp:matrix,vertices:vertices.clone(),indices:indices.clone(),alpha_mask:mask});
        }
        let key=baked.then_some(exact_gpu_device::ShaderKey(std::array::from_fn(|i|i as u8)));
        let frame=build_geometry_id_frame_with_shader(&scene,u32::MAX-12,0x11223344,0x1234567887654321,key).unwrap();
        let data=exact_gpu_device::encode(&frame);
        println!("idp_scene_vector(n: {n}, baked: {baked}, mesh: b\"{}\", expected: b\"{}\")",escaped(&words),escaped(&data));
    }}
}
