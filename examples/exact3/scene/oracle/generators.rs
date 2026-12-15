use std::io::Write;
use serde_json::Value;
include!(concat!(env!("TMPDIR"),"/generators.rs"));
include!("adapter/spec.rs");
fn main(){
    for (family,name) in ["exgl","shadows","motion"].into_iter().enumerate(){
        let raw=std::fs::read(format!("{}/scene/tables/{name}.json",env!("RUST_TREE"))).unwrap();
        let mut table:Value=serde_json::from_slice(&raw).unwrap();
        let file_name=["exgl_source","shadow_source","motion_source"][family];
        let mut f=std::fs::File::create(format!("{file_name}.bin")).unwrap();
        for round in 0..2 {
            if round!=0 {
                let mut seed=764u32;
                seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
                table["magic_ascii"]="ABCD".into();table["magic_bytes"]=serde_json::json!([65,66,67,68]);
                table["magic_le"]=u32::from_le_bytes(*b"ABCD").into();
                table["tail_magic_le"]=seed.into();
                table["version"]=37.into();
                table["max_layers"]=12.into();
                if family==2 {table["prop_mask"]["background"]=128.into();}
            }
            let values=spec(&table,family as u32);
            let outputs=match family{
                0=>{let (a,b,c)=exgl::generate(&table);vec![a,b,c]},
                1=>{let (a,b,c)=shadow::generate(&table);vec![a,b,c]},
                _=>{let (a,b)=motion::generate(&table);vec![a,b]}
            };
            for (target,text) in outputs.iter().enumerate(){
                for v in [target as u32,values.len() as u32].iter().chain(&values).chain([&(text.len() as u32)]){f.write_all(&v.to_le_bytes()).unwrap()}
                f.write_all(text.as_bytes()).unwrap()
            }
        }
    }
}
