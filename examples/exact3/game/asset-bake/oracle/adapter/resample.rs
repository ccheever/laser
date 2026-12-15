pub(crate) fn build_rgba_chain(bytes:&[u8], srgb:bool, seeds:Seeds)->Result<(u32,Vec<u8>), Fault>{
    let [w,h]=png::size(bytes,seeds).map_err(picture_fault)?;
    let size=ab_bridge::ab_picture_class(w,h).unwrap();
    if size==0 {return Err(picture_fault("picture exceeds the largest size class".into()));}
    let img=png::decode(bytes,seeds).map_err(picture_fault)?;
    let n=ab_bridge::ab_rgba_chain(&img.rgba,w,h,srgb,&mut [],&mut []).unwrap();
    let mut data=vec![0;n as usize];
    let mut scratch=vec![0;(size*size) as usize];
    assert_eq!(ab_bridge::ab_rgba_chain(&img.rgba,w,h,srgb,&mut scratch,&mut data).unwrap(), n);
    Ok((size,data))
}

pub fn bake_astc4x4(bytes:&[u8], srgb:bool, seeds:Seeds)->Result<Vec<u8>, Fault>{
    let (size,chain)=build_rgba_chain(bytes,srgb,seeds)?;
    let rgba=compress::encode_chain(&chain,size,srgb,Encoding::Rgba8)?;
    transcode_record_to_astc4x4(&rgba)
}
