pub fn encode_bytes(xs:&[ShadowLayer])->Result<Vec<u8>,&'static str>{
    let input=layers(xs);
    buffers(input.len(),|d,_|k::scene_encode_shadow(&input,d).unwrap())
}
pub fn encode_base64_wire(xs:&[ShadowLayer])->Result<String,&'static str>{
    let input=layers(xs);
    Ok(String::from_utf8(buffers(input.len(),|d,w|k::scene_effect_wire(&input,false,true,w,d).unwrap())?).unwrap())
}
fn unpack(data:Vec<u8>)->Vec<ShadowLayer>{
    let mut b=Output(&data);
    let mut xs=Vec::new();
    while !b.0.is_empty(){
        xs.push(ShadowLayer{inset:b.word()!=0,offset_x:b.scalar(),offset_y:b.scalar(),blur:b.scalar(),
            spread:b.scalar(),light_rgba:b.word(),dark_rgba:b.word()});
    }
    xs
}
pub fn decode_bytes(input:&[u8])->Result<Vec<ShadowLayer>,&'static str>{
    Ok(unpack(buffers(input.len(),|d,_|k::scene_decode_shadow(input,d).unwrap())?))
}
pub fn decode_base64_wire(input:&str)->Result<Vec<ShadowLayer>,&'static str>{
    Ok(unpack(buffers(input.len(),|d,w|k::scene_effect_wire(input.as_bytes(),false,false,w,d).unwrap())?))
}
