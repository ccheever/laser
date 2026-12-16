use exact_game_id_pass::*;
use exact_game_core::{Entity,Owner};
use exact_gpu_device::{Command,Frame,Handle};
use std::time::Instant;
#[allow(dead_code)]
mod k { include!(concat!(env!("S"),"/abi/port.rs")); }
fn typed(spec:IdTargetSpec,draw_commands:Vec<Command>,bytes:Vec<u8>)->Frame {
    use k as laser_k;
    include!("adapter/gpu.rs")
}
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
fn scaling(n:u32,owners:u32) {
    let mut t=ProducerIdTable::new();
    t.reserve_producer("id",1,n).unwrap();
    let mut index=vec![];
    let mut rows=vec![0;n as usize*4];
    let mut keys=vec![0;n as usize*9];
    for slot in 0..n {
        let entity=(n-slot)%owners;
        let id=t.register("id",Owner::Entity(Entity{index:entity,generation:1}),true).unwrap();
        let prev=index.len() as u32;
        index.resize(k::idp_index_credit(&index,id).unwrap() as usize,0);
        assert_eq!(k::idp_index(&mut index,prev,id,slot).unwrap() as usize,index.len());
        let i=slot as usize;
        k::idp_record(&mut rows[4*i..],&mut keys[9*i..],slot*9,id,0,entity,1,&[],true).unwrap();
        assert_eq!(k::idp_get(&index,id).unwrap(),slot);
    }
    let data:Vec<u8>=(0..65536u32).flat_map(|i|encode_id(i%n+1).unwrap()).collect();
    let buf=IdBuffer::from_rgba8(256,256,data.clone()).unwrap();
    let now=Instant::now();
    let expected=buf.pick_region(0,0,256,256,&t).unwrap();
    let rust_ns=now.elapsed().as_nanos();
    let now=Instant::now();
    let mut bins=vec![0;k::idp_bin_words(n).unwrap() as usize];
    let region=k::IdpRegion{x:0,y:0,w:256,h:256};
    assert_eq!(k::idp_scan(&data,&[],&rows,&index,&mut bins,256,256,region).unwrap(),0);
    let count=k::idp_order(&rows,&keys,&mut bins,true).unwrap() as usize;
    let k_ns=now.elapsed().as_nanos();
    assert_eq!(count,expected.len());
    for (entry,bin) in expected.iter().zip(bins[1..].chunks_exact(6)){
        let entity=(n-bin[0] as u32)%owners;
        assert_eq!(entry,&(Owner::Entity(Entity{index:entity,generation:1}),bin[1]));
    }
    println!("scale {n} {owners} {rust_ns} {k_ns}");
}
fn main(){
    let mut s=0x8cf9233du32;
    let mut total=0;
    let mut scene=IdScene{width:1,height:1,items:vec![IdDrawItem{
        id:1,mvp:[[0.;4];4],vertices:vec![],indices:vec![],alpha_mask:None}]};
    for i in 0..1_000_000u32 {
        s=s.wrapping_mul(1664525).wrapping_add(1013904223);
        let id=match i%8 {0=>0,1=>MAX_OBJECT_ID,2=>MAX_OBJECT_ID+1,3=>s,_=>s&0xffffff};
        let px=match i%6 {0=>s,1=>0,2=>s&0xffffff,3=>0xffffffff,4=>s&0xff000000,_=>s|0xff000000};
        assert_eq!(k::idp_encode_id(id).unwrap(),encode(id),"id {id}");
        assert_eq!(k::idp_decode_id(px).unwrap(),decode(px),"rgba {px:08x}");
        let bytes=s.to_le_bytes().repeat((i%5) as usize);
        let mut commands=vec![Command::EndRenderPass;(i%4) as usize];
        if i&4!=0 {commands.push(Command::ReadTexture{texture:Handle::new(i,s),into:u64::from(i)});}
        let src=exact_gpu_device::encode(&Frame{commands:commands.clone(),bytes:bytes.clone()});
        let spec=IdTargetSpec{width:s,height:i,texture:Handle::new(s,i),view:Handle::new(i,s),readback_id:u64::from(s)*41};
        let target=k::IdpTargetSpec{width:s,height:i,texture:(u64::from(i)<<32)|u64::from(s),view:(u64::from(s)<<32)|u64::from(i),readback:spec.readback_id};
        let mut dst=[0;256];
        let used=k::idp_build_id_readback_frame(&target,&src,bytes.len() as u32,&mut dst).unwrap() as usize;
        let actual=typed(spec,commands.clone(),bytes.clone());
        let expected=build_id_readback_frame(spec,commands,bytes);
        assert_eq!(exact_gpu_device::encode(&actual),exact_gpu_device::encode(&expected),"envelope {i}");
        assert_eq!(&dst[..used],exact_gpu_device::encode(&expected),"frame {i} {s} {src:?}");
        let (w,h)=(s%7,(s>>8)%7);
        let n=match i%4 {0=>0,1=>w*h,2=>(w*h).saturating_sub(1),_=>w*h+1};
        let mask=k::IdpMask{w,h,cutoff:s&255};
        scene.items[0].alpha_mask=Some(IdAlphaMask{width:w,height:h,alpha:vec![0;n as usize],cutoff:s as u8});
        let code=k::idp_validate(1,&[],&[0.;16],&[],mask,n as u64,usize::MAX as u64,true).unwrap();
        let answer=if code==0 {Ok(())} else {
            let mut text=[0;64];
            let length=k::idp_geometry_message(code,&mut text).unwrap() as usize;
            Err(String::from_utf8(text[..length].to_vec()).unwrap())
        };
        assert_eq!(answer,scene.validate().map_err(|err|match err {
            IdError::InvalidGeometry(msg)=>msg.to_string(), _=>panic!("{err:?}")}),
            "mask {i} {w}x{h} bytes={n}");
        total+=1;
    }
    println!("generated {total}");
    for n in [1,16,256,1000,4096] { scaling(n,n); }
    scaling(1000,37);
}
