fn picture(bytes:&[u8],srgb:bool,encoding:Encoding,seeds:Seeds,mode:u32)->Result<(u32,Vec<u8>),Fault>{
    let mut state=[0u32;10];
    let mut msg=[0u8;160];
    let (mut idat,mut raw,mut pixels)=(vec![],vec![],vec![]);
    let (mut scratch,mut chain,mut dst)=(vec![],vec![],vec![]);
    loop{
        let status=ab_bridge::ab_picture_bake(bytes,mode,encoding as u32,png::tag(seeds),srgb,&mut state,
            &mut idat,&mut raw,&mut pixels,&mut scratch,&mut chain,&mut dst,&mut msg).unwrap();
        let size=state[5];
        match status{
            0=>return Ok((size,if mode==2{chain}else{dst})),
            1=>return Err(picture_fault(String::from_utf8(msg[..state[9]as usize].to_vec()).unwrap())),
            2=>{
                let found=[Encoding::Rgba8,Encoding::Astc4x4,Encoding::Astc8x8,Encoding::Bc7][state[8]as usize];
                return Err(Fault::new("A-model-picture",
                    format!("KTX2 encoding `{found:?}` does not match requested `{encoding:?}`"),
                    "supply a KTX2 matching the requested encoding, or encode from PNG"));
            }
            3..=6=>return Err(picture_fault(["picture size is not a valid model picture class",
                "invalid RGBA mip chain length","invalid mip chain","invalid encoded mip chain"][(status-3)as usize].into())),
            7=>return Err(picture_fault("invalid ASTC 4x4 mip chain".into())),
            101..=127=>return Err(Fault::new("A-model-picture",
                format!("KTX2 refused: {}",compress::KTX_ERRORS[(status-100)as usize]),
                "export uncompressed top-left KTX2 with complete ASTC 4x4, ASTC 8x8, or BC7 mips for 256/512/1024")),
            254=>{
                scratch.resize((size*size)as usize,0);
                chain.resize(state[6]as usize,0);
                dst.resize(state[7]as usize,0);
            }
            256=>idat.resize(state[2]as usize,0),
            257=>{
                raw.resize(state[3]as usize,0);
                pixels.try_reserve_exact(state[4]as usize).map_err(|_|picture_fault("does not fit in memory".into()))?;
                pixels.resize(state[4]as usize,0);
            }
            _=>unreachable!(),
        }
    }
}

pub fn bake(bytes:&[u8],srgb:bool,seeds:Seeds)->Result<Vec<u8>,Fault>{
    bake_encoded(bytes,srgb,Encoding::Rgba8,seeds)
}

pub fn bake_encoded(bytes:&[u8],srgb:bool,encoding:Encoding,seeds:Seeds)->Result<Vec<u8>,Fault>{
    picture(bytes,srgb,encoding,seeds,0).map(|r|r.1)
}

pub fn bake_ktx2(bytes:&[u8],srgb:bool)->Result<Vec<u8>,Fault>{
    picture(bytes,srgb,Encoding::Rgba8,Seeds::default(),1).map(|r|r.1)
}

pub(crate) fn build_rgba_chain(bytes:&[u8],srgb:bool,seeds:Seeds)->Result<(u32,Vec<u8>),Fault>{
    picture(bytes,srgb,Encoding::Rgba8,seeds,2)
}

pub fn bake_astc4x4(bytes:&[u8],srgb:bool,seeds:Seeds)->Result<Vec<u8>,Fault>{
    picture(bytes,srgb,Encoding::Astc4x4,seeds,3).map(|r|r.1)
}
