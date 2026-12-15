use super::{bytes,word};
use std::fs::File;
use exact_scene::{RECORD_LAYOUTS,focus_record_layouts::FOCUS_RECORD_LAYOUTS};
include!(concat!(env!("TMPDIR"),"/layout_decls.rs"));

pub fn harvest() {
    let mut f=File::create("layouts.bin").unwrap();
    let rows=RECORD_LAYOUTS.iter().chain(FOCUS_RECORD_LAYOUTS).collect::<Vec<_>>();
    for row in &rows {
        bytes(&mut f,row.name.as_bytes());
        word(&mut f,row.fields.len() as u32);
        for field in row.fields {
            bytes(&mut f,field.name.as_bytes());
            let (ty,count)=declaration(row.name,field.name);
            let kind=match ty {
                "u32"|"f32"|"ColourRole"=>0,
                "u64"|"i64"=>1,
                _=>2+rows.iter().position(|r|r.name==ty).unwrap() as u32,
            };
            for v in [kind,count,field.offset as u32,field.width as u32] {word(&mut f,v)}
        }
        for v in [row.stride,row.align,row.padding.len()] {word(&mut f,v as u32)}
        for &(name,offset,width) in row.padding {
            bytes(&mut f,name.as_bytes());
            word(&mut f,offset as u32);
            word(&mut f,width as u32);
        }
    }
}
