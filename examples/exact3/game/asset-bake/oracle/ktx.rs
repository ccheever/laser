use crate::hex;
use exact_game_asset_bake::{compress,model_picture};
include!("ktx_errors.rs");

fn sample(s:&[u8],srgb:bool){
    let (code,enc,answer)=match compress::ingest_ktx2(s,srgb){
        Ok((e,b))=>(0,e as u32,b),
        Err(f)=>{
            assert_eq!(f.id,"A-model-picture");
            let reason=f.message.strip_prefix("KTX2 refused: ").unwrap();
            (KTX_ERRORS.iter().position(|&v| v==reason).unwrap(),0,Vec::new())
        }
    };
    println!("ktx {srgb} {code} {enc} {} {}",hex(s),hex(&answer));
}

pub fn harvest(){
    let levels:Vec<Vec<u8>>=(0..9).map(|m| {
        let side=(256usize>>m).div_ceil(8);
        vec![m as u8;side*side*16]
    }).collect();
    let valid=build_ktx2(172,256,256,9,0,Some(b"rd\0"),&levels);
    sample(&valid,true);
    let header=&valid[..320];
    sample(header,false);
    for n in [0,79,80,295,296,320]{sample(&header[..n],true);}
    for (p,x) in [(0,0),(12,0),(16,0),(20,255),(24,1),(28,1),(32,1),(36,2),(40,8),
        (44,1),(64,1),(72,1),(48,1),(52,2),(56,0),(60,0),(60,1),(60,23),(296,22),
        (314,115),(88,9),(96,9)] {
        let mut b=header.to_vec(); b[p]=x; sample(&b,true);
    }
    for vk in [145,146,157,158,171,172,37,147]{
        let mut b=header.to_vec(); b[12]=vk; sample(&b,vk%2==0);
    }
    for p in [0u64,u64::MAX,320] {
        let mut b=header.to_vec(); b[80..88].copy_from_slice(&p.to_le_bytes());sample(&b,true);
    }
    let mut b=header.to_vec();
    b[300..318].fill(42);
    sample(&b,true);
    let mut b=header.to_vec();
    b.extend([0;28]);
    b[48..52].copy_from_slice(&320u32.to_le_bytes());
    b[52]=28;
    sample(&b,true);
    b[320]=28; b[334]=1;
    sample(&b,true);
    b[334]=2; sample(&b,true);
    for s in [&b""[..],&b"EXAR"[..],&b"EXAR\x06\x01\0\0\0\0\0\0\0\0\0\0"[..]]{
        let error=model_picture::transcode_record_to_astc4x4(s).unwrap_err();
        assert_eq!(error.message,"invalid model picture record");
        println!("transcode -1 {}",hex(s));
    }
    let record=compress::ingest_ktx2(&valid,true).unwrap().1;
    let error=model_picture::transcode_record_to_astc4x4(&record).unwrap_err();
    assert_eq!(error.message,"expected an uncompressed RGBA8 model picture record");
    println!("transcode -2 {}",hex(&record));
    println!("z1digest {}",astc_z1_digest());
}

pub fn blocks(){
    let mut state=0x1152accd_u32;
    for enc in 1..=3 {
        let size=if enc==2 {8} else {4};
        for trial in 0..9 {
            let mut texels=[[0u8;4];64];
            for (i,p) in texels.iter_mut().enumerate(){
                for (k,c) in p.iter_mut().enumerate(){
                    state=state.wrapping_mul(1664525).wrapping_add(1013904223);
                    *c=match trial {
                        0=>[17,60,127,255][k],
                        1=>[i as u8,255-i as u8,13,255][k],
                        2=>if k==3 {i as u8*3} else {128},
                        _=>(state>>24) as u8
                    };
                }
            }
            let (w,h)=match trial{5=>(1,1),6=>(2,1),7=>(size-1,size-2),_=>(size,size)};
            let small=texels[..16].try_into().unwrap();
            let answer=match enc{
                1=>compress::encode_astc_4x4(small,w,h),
                2=>compress::encode_astc_8x8(&texels,w,h),
                _=>compress::encode_bc7_mode6(small,w,h)
            };
            println!("pack {enc} {w} {h} {} {}",hex(texels[..size*size].as_flattened()),hex(&answer));
        }
    }
}
