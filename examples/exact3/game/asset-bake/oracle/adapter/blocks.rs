pub fn encode_chain(rgba_chain:&[u8], size:u32, srgb:bool, encoding:Encoding)->Result<Vec<u8>,Fault>{
    let mut record=Vec::new();
    loop{
        let n=ab_bridge::ab_encode_chain(rgba_chain,size,srgb.into(),encoding as u32,&mut record).unwrap();
        if n<0 {
            let message=["picture size is not a valid model picture class","invalid RGBA mip chain length",
                "invalid mip chain","invalid encoded mip chain"][(-n-1) as usize];
            return Err(Fault::new("A-model-picture",message.into(),
                "export a PNG of at most 1024 pixels on either side"));
        }
        if n as usize==record.len(){return Ok(record)}
        record.resize(n as usize,0);
    }
}

pub fn astc_void_extent(c:[u8;4])->[u8;16] {
    let mut result=[0;16];
    assert!(ab_bridge::ab_encode_void_extent(&c,&mut result).unwrap());
    result
}

fn block(px:&[[u8;4]],enc:u32,w:usize,h:usize)->[u8;16]{
    let mut result=[0;16];
    assert!(ab_bridge::ab_compress_block(px.as_flattened(),enc,w.try_into().unwrap(),h.try_into().unwrap(),&mut result).unwrap());
    result
}
pub fn encode_astc_4x4(texels:&[[u8;4];16],valid_w:usize,valid_h:usize)->[u8;16]{
    block(texels,1,valid_w,valid_h)
}
pub fn encode_astc_8x8(texels:&[[u8;4];64],valid_w:usize,valid_h:usize)->[u8;16]{
    block(texels,2,valid_w,valid_h)
}
pub fn encode_bc7_mode6(texels:&[[u8;4];16],valid_w:usize,valid_h:usize)->[u8;16]{
    block(texels,3,valid_w,valid_h)
}
