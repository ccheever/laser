#[path="tests/device/mod.rs"]
mod device;
#[path="tests/sampling/mod.rs"]
mod inputs;
#[path="tests/sampling.rs"]
mod sampling;
#[path="tests/material_maps/scene.rs"]
mod maps;
#[path="tests/probe/target.rs"]
mod target;
use exact_gpu_device::{Frame,encode,decode};
use g3_native as k;
include!("browser_reference.rs");

fn encode_page(material:bool,frame:&Frame)->Vec<u8>{
    let wire=encode(frame);
    let n=wire.len();
    let mut dst=vec![0;n+4];
    let q=k::g3_map_frame(material,&wire,&mut vec![0;n*2+1024],&mut vec![0;n],&mut dst).unwrap();
    assert_eq!(q.status,0);
    assert_eq!(q.completed as usize+usize::from(material),frame.commands.len());
    dst.truncate(q.detail as usize);
    dst
}
fn sample(seed:u8)->Frame {
    let scene=k::g3_map_scene(false,seed.into()).unwrap();
    let frame=match scene.status{
        1=>inputs::frame_at(scene.detail as u8),
        2=>inputs::model::model_frame(scene.detail as u8),
        _=>unreachable!()
    };
    let bytes=encode_page(false,&frame);
    assert_eq!(bytes,reference_sampling(seed));
    decode(&bytes[4..]).unwrap()
}
// The original sampling test module is linked unchanged. Run its
// original scene builders through the browser export before GPU submit.
mod sampling_scene {
    pub use crate::inputs::expected;
    pub fn frame_at(seed:u8)->crate::Frame {crate::sample(seed)}
    pub mod model {
        pub use crate::inputs::model::{CASES,accepted};
        pub fn model_frame(seed:u8)->crate::Frame {crate::sample(seed+3)}
    }
}
fn record(data:&[u8],catalogue:bool,digest:u64)->&[u8]{
    let q=k::g3_map_record(data,catalogue,digest).unwrap();
    assert_eq!(q.status,0);
    &data[q.detail as usize..][..q.completed as usize]
}
#[test]
fn baked_frame(){
    assert_eq!(k::g3_map_scene(true,0).unwrap().status,3);
    let dir=std::path::PathBuf::from(std::env::var_os("G3_BAKED").unwrap());
    let data=std::fs::read(dir.join("material-maps.bin")).unwrap();
    let (frame,_)=maps::render(false,record(&data,true,0),|d|record(&data,false,d).to_vec());
    let page=encode_page(true,&frame);
    assert_eq!(page,reference_material(&data));
    assert_eq!(page[4..],std::fs::read(dir.join("material-maps.frame")).unwrap());
}
