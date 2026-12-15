fn encode(doc:&ExglDocument,version:u16)->Vec<u8>{
    let mut doc=doc.clone();
    doc.version=version;
    let input=document(&Ok(doc));
    buffers(input.len(),|d,_|k::scene_encode_exgl(&input,d).unwrap()).unwrap()
}
pub fn encode_v3(doc:&ExglDocument)->Vec<u8>{encode(doc,3)}
pub fn encode_v2(doc:&ExglDocument)->Vec<u8>{encode(doc,2)}
pub fn encode_v1(lines:&[ExglLine],out:&mut Vec<u8>){
    out.extend(encode(&ExglDocument{lines:lines.to_vec(),..Default::default()},1))
}
pub fn encode_base64(input:&[u8])->String{
    String::from_utf8(buffers(input.len(),|d,_|k::base_encode64(input,d).unwrap()).unwrap()).unwrap()
}
fn unpack(data:Vec<u8>)->Result<ExglDocument,&'static str>{
    let mut b=Output(&data);
    let version=b.word() as u16;
    if version==0 {return Err(diagnostic(b.0))}
    let rtl=b.word()!=0;
    let source_text=b.text();
    let mut lines=Vec::new();
    for _ in 0..b.word(){
        let mut line=ExglLine{origin_x:b.scalar(),origin_y:b.scalar(),baseline:b.scalar(),used:b.scalar(),height:b.scalar(),runs:Vec::new()};
        for _ in 0..b.word(){
            let mut run=ExglRun{face_index:b.word(),size_bits:b.word(),color_rgba:b.word(),decorations:b.word() as u8,glyphs:Vec::new()};
            for _ in 0..b.word(){
                run.glyphs.push(ExglGlyph{gid:b.word() as u16,x:b.scalar(),y:b.scalar(),advance:b.scalar(),source_start:b.word(),source_end:b.word()});
            }
            line.runs.push(run);
        }
        lines.push(line);
    }
    assert!(b.0.is_empty());
    Ok(ExglDocument{version,rtl,source_text,lines})
}
pub fn decode_raw(input:&[u8])->Result<ExglDocument,&'static str>{
    unpack(buffers(input.len(),|d,_|k::scene_decode_exgl(input,d).unwrap())?)
}
pub fn decode_base64(input:&str)->Result<ExglDocument,&'static str>{
    unpack(buffers(input.len(),|d,w|k::scene_decode_exgl64(input.as_bytes(),w,d).unwrap())?)
}
