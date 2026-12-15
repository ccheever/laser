use super::{bytes,word};
use exact_scene::exgl::{self, *};
use std::io::Write;

include!(concat!(env!("TMPDIR"), "/exgl_cases.rs"));

fn record(tag:u8,input:&[u8],output:&[u8]) {
    let mut w=std::fs::OpenOptions::new().append(true).create(true).open("exgl.bin").unwrap();
    w.write_all(&[tag]).unwrap();
    bytes(&mut w,input);
    bytes(&mut w,output);
}

fn encode_base64(input:&[u8])->String {
    let result=exgl::encode_base64(input);
    record(0,input,result.as_bytes());
    result
}

fn document(result:&Result<ExglDocument,&'static str>)->Vec<u8> {
    let mut v=vec![];
    match result {
        Err(err)=>{word(&mut v,0); v.extend(err.as_bytes());}
        Ok(doc)=>{
            word(&mut v,doc.version.into());
            word(&mut v,doc.rtl as u32);
            bytes(&mut v,doc.source_text.as_bytes());
            word(&mut v,doc.lines.len() as u32);
            for l in &doc.lines {
                for f in [l.origin_x,l.origin_y,l.baseline,l.used,l.height] {word(&mut v,f.to_bits())}
                word(&mut v,l.runs.len() as u32);
                for r in &l.runs {
                    for n in [r.face_index,r.size_bits,r.color_rgba,r.decorations.into(),r.glyphs.len() as u32] {word(&mut v,n)}
                    for g in &r.glyphs {
                        for n in [g.gid.into(),g.x.to_bits(),g.y.to_bits(),g.advance.to_bits(),g.source_start,g.source_end] {word(&mut v,n)}
                    }
                }
            }
        }
    }
    v
}

fn decode_raw(raw:&[u8])->Result<ExglDocument,&'static str> {
    let answer=exgl::decode_raw(raw);
    record(1,raw,&document(&answer));
    answer
}

fn decode_base64(wire:&str)->Result<ExglDocument,&'static str> {
    let answer=exgl::decode_base64(wire);
    record(2,wire.as_bytes(),&document(&answer));
    answer
}

pub fn harvest() {
    std::fs::write("exgl.bin",[]).unwrap();
    run();
    let raw=encode_v3(&sample_v3_doc());
    for end in [0,4,8,11,12,15,16,24,32,raw.len()-1] {let _=decode_raw(&raw[..end]);}
    // Two runs with one glyph in the first. The second runs out
    // just before decorations (u8) or the glyph count (u32).
    let mut partial=vec![0;92];
    partial[..4].copy_from_slice(b"EXGL");
    partial[4]=3;
    partial[8]=1;
    partial[36]=2;
    partial[53]=1;
    for end in 90..=92 {let _=decode_raw(&partial[..end]);}
    for wire in ["AB==","AAB=","AA=A","AA!+","=!AA","AA==AAAA"] {let _=decode_base64(wire);}
    let mut seed=1209;
    for _ in 0..24 {
        let mut sample=raw.clone();
        let index=super::random(&mut seed) as usize%sample.len();
        sample[index]^=1<<(super::random(&mut seed)%8);
        let _=decode_raw(&sample);
    }
}

fn encode_v3(doc:&ExglDocument)->Vec<u8> {
    let wire=exgl::encode_v3(doc);
    record(3,&document(&Ok(doc.clone())),&wire);
    wire
}

fn encode_v2(doc:&ExglDocument)->Vec<u8> {
    let wire=exgl::encode_v2(doc);
    record(3,&document(&Ok(doc.clone())),&wire);
    wire
}

fn encode_v1(lines:&[ExglLine],wire:&mut Vec<u8>) {
    let start=wire.len();
    exgl::encode_v1(lines,wire);
    let doc=ExglDocument{version:1,rtl:false,source_text:String::new(),lines:lines.to_vec()};
    record(3,&document(&Ok(doc)),&wire[start..]);
}
