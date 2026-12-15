use std::io::Write;
use serde_json::Value;
include!(concat!(env!("TMPDIR"),"/generators.rs"));
include!("adapter/spec.rs");
fn main(){
    for (family,name) in ["exgl","shadows","motion"].into_iter().enumerate(){
        let raw=std::fs::read(format!("{}/scene/tables/{name}.json",env!("RUST_TREE"))).unwrap();
        let file_name=["exgl_source","shadow_source","motion_source"][family];
        let mut f=std::fs::File::create(format!("{file_name}.bin")).unwrap();
        for round in 0..3 {
            let mut table:Value=serde_json::from_slice(&raw).unwrap();
            if round==1 {
                let mut seed=764u32;
                seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
                table["magic_ascii"]="ABCD".into();table["magic_bytes"]=serde_json::json!([65,66,67,68]);
                table["magic_le"]=u32::from_le_bytes(*b"ABCD").into();
                table["tail_magic_le"]=seed.into();
                table["version"]=37.into();
                table["max_layers"]=12.into();
                if family==2 {table["prop_mask"]["background"]=128.into();}
            }
            if round==2 {
                let paths:&[(&str,u64)]=match family{
                    0=>&[("/flags/rtl",65536),("/decorations/underline",256),("/decorations/line_through",256),("/min_version",65536),("/max_version",65536)],
                    1=>&[("/flags/inset",256)],
                    _=>&[("/version",256),("/max_stops",256),("/entry_flags/infinite",256),("/prop_mask/opacity",256)],
                };
                for &(path,delta) in paths {
                    let field=table.pointer_mut(path).unwrap();
                    *field=(field.as_u64().unwrap()+delta).into();
                }
            }
            let values=spec(&table,family as u32);
            let outputs=match family{
                0=>{let (a,b,c)=exgl::generate(&table);vec![a,b,c]},
                1=>{let (a,b,c)=shadow::generate(&table);vec![a,b,c]},
                _=>{let (a,b)=motion::generate(&table);vec![a,b]}
            };
            let kotlin=if round==0 && family==0{
                let path=std::path::Path::new(env!("RUST_TREE"))
                    .join("android/hybrid/app/src/main/java/exact/android/tier2/ExglWire.kt");
                let checked=std::fs::read_to_string(path).unwrap();
                assert_eq!(outputs[2],checked,"P15 Kotlin EXGL drift");
                Some(checked)
            }else{None};
            for (target,generated) in outputs.iter().enumerate(){
                let text=if target==2{kotlin.as_ref().unwrap_or(generated)}else{generated};
                for v in [target as u32,values.len() as u32].iter().chain(&values).chain([&(text.len() as u32)]){f.write_all(&v.to_le_bytes()).unwrap()}
                f.write_all(text.as_bytes()).unwrap()
            }
        }
    }
}
