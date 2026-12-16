#![allow(dead_code)]
use exact_game_asset::model_picture::Encoding;
use exact_game_asset_bake::{compress,model_picture,Seeds};
mod encode;
mod game;
mod models;
pub use exact_game_asset_bake::Baked;
mod dual {
    use super::{ab_bridge,Encoding};
    use exact_game_asset::AssetBundle;
    #[derive(Debug)]
    pub struct Fault(String);
    impl Fault {
        fn new(id:&str,why:String,fix:&str)->Self {Self(format!("{id} {why} {fix}"))}
    }
    include!("adapter/bundle.rs");
}
mod ab_bridge {
    include!(concat!(env!("S"), "/abi/bake.rs"));
}

// Drive the public K request loop separately from the level checks.
// A plain RGBA result must not ask for a second full chain.
fn pipeline(src:&[u8],mode:u32,enc:Encoding,srgb:bool)->Vec<u8>{
    let mut state=[0;10];
    let mut msg=[0;160];
    let (mut compressed,mut raw,mut pixels)=(vec![],vec![],vec![]);
    let (mut scratch,mut chain,mut dst)=(vec![],vec![],vec![]);
    for _ in 0..5{
        let code=ab_bridge::ab_picture_bake(src,mode,enc as u32,0,srgb,&mut state,&mut compressed,
            &mut raw,&mut pixels,&mut scratch,&mut chain,&mut dst,&mut msg).unwrap();
        match code{
            0=>return if mode==2{chain}else{dst},
            256=>compressed.resize(state[2]as usize,0),
            257=>{raw.resize(state[3]as usize,0);pixels.resize(state[4]as usize,0);}
            254=>{
                if mode==0 && enc==Encoding::Rgba8{assert_eq!(state[6],0);}
                chain.resize(state[6]as usize,0);
                dst.resize(state[7]as usize,0);
                scratch.resize((state[5]*state[5])as usize,0);
            }
            _=>panic!("picture mode {mode} failed {code}"),
        }
    }
    panic!("picture request did not finish");
}

fn main(){
    use Encoding::*;
    let mut count=0;
    let mut state=0xa6b5402du32;
    for (w,h) in [(3u32,7u32),(256,256)] {
        let px=(0..w*h*4).map(|_| {
            state=state.wrapping_mul(1664525).wrapping_add(1013904223);
            (state>>24) as u8
        }).collect::<Vec<_>>();
        let png=encode::rgba_png(w,h,&px);
        for srgb in [false,true] {
            let rgba=model_picture::bake(&png,srgb,Seeds::default()).unwrap();
            let n=ab_bridge::ab_rgba_chain(&px,w,h,srgb,&mut [],&mut []).unwrap() as usize;
            let mut chain=vec![0;n];
            let mut scratch=vec![0;256*256];
            assert_eq!(ab_bridge::ab_rgba_chain(&px,w,h,srgb,&mut scratch,&mut chain).unwrap() as usize,n);
            compare(&chain,&rgba[16..]);
            compare(&pipeline(&png,2,Rgba8,srgb),&chain);
            for enc in [Rgba8,Astc4x4,Astc8x8,Bc7] {
                let result=compress::encode_chain(&chain,256,srgb,enc).unwrap();
                let mut data=vec![0;result.len()];
                assert_eq!(ab_bridge::ab_encode_chain(&chain,256,srgb.into(),enc as u32,&mut data).unwrap(),result.len() as i64);
                compare(&data,&result);
                compare(&pipeline(&png,0,enc,srgb),&result);
                count+=1;
            }
            let z1=model_picture::bake_astc4x4(&png,srgb,Seeds::default()).unwrap();
            let mut data=vec![0;z1.len()];
            assert_eq!(ab_bridge::ab_transcode_record_to_astc4x4(&rgba,&mut data).unwrap(),z1.len() as i64);
            compare(&data,&z1);
            compare(&pipeline(&png,3,Astc4x4,srgb),&z1);
            count+=1;
        }
    }
    let mut input=game::game(0,None);
    input.files.extend([("m.glb".into(),models::textured("paint.png",true)),
        ("paint.png".into(),game::picture(4,2,1))]);
    input.files.sort();
    input.declared.push(game::declared("m.glb",5,&[],1));
    let baked=exact_game_asset_bake::bake(&input,&Default::default(),Seeds::default()).unwrap();
    let (_,expected)=model_picture::bake_dual_family(&baked).unwrap();
    let (bundle,actual)=dual::bake_dual_family(&baked).unwrap();
    compare(&actual,&expected);
    compare(&bundle.encode().unwrap(),&expected);
    println!("{count} 1");
}

fn compare(a:&[u8],b:&[u8]){
    assert_eq!(a.len(),b.len());
    if let Some(i)=a.iter().zip(b).position(|(x,y)|x!=y) {
        panic!("record byte {i} K={} Rust={}",a[i],b[i]);
    }
}
