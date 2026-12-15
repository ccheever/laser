use serde_json::Value;
use std::io::Write;
use std::fs::File;
include!(concat!(env!("TMPDIR"),"/vectors.rs"));

const GROUPS:[&str;5]=["roles","kinds","tables","records","vector_kinds"];
const VERSIONS:[&str;9]=["version","core_version","typography_version","native_version","admission_version",
    "vector_version","typography_vector_version","native_vector_version","admission_vector_version"];
fn packet(table:&Value,mode:u32,flavor:u32)->(Vec<u32>,Vec<u32>) {
    let output=if mode==2 {vector_build::headers(table,flavor.into())}
               else {vector_build::select(table,mode==1,flavor.into())};
    let names=GROUPS.iter().flat_map(|key|table[key].as_array().unwrap()).map(|r|&r["name"]).collect::<Vec<_>>();
    let mut args=vec![mode,flavor];
    let mut expected=vec![];
    let version=|v:&Value| {
        let n=v.as_u64().unwrap_or_default();
        [u32::from(!v.is_null()),n as u32,(n>>32) as u32]
    };
    for key in VERSIONS {args.extend(version(&table[key]))}
    for key in &VERSIONS[..5] {expected.extend(version(&output[key]))}
    let mut index=0;
    for (group,key) in GROUPS.iter().enumerate() {
        let rows=table[key].as_array().unwrap();
        args.push(rows.len() as u32);
        for row in rows {
            let name=names.iter().position(|&n|n==&row["name"]).unwrap();
            let feature=match row["feature"].as_str(){
                Some("vectors")=>1,Some("admission")=>2,Some("native")=>3,_=>0,
            };
            let typography=row["typography_fields"].as_array().map_or(0,Vec::len);
            args.extend([name as u32,feature,typography as u32,(row["name"]=="image") as u32]);
        }
        let answer=output[key].as_array().unwrap();
        expected.push(answer.len() as u32);
        for actual in answer {
            let mut slot=rows.iter().position(|r|r["name"]==actual["name"]).unwrap()+index;
            let mut extra=0;
            let mut candidate=rows[slot-index].clone();
            if group==1 && candidate!=*actual {
                let v=table["vector_kinds"].as_array().unwrap().iter().position(|r|r==actual).unwrap();
                slot=names.len()-table["vector_kinds"].as_array().unwrap().len()+v;
                candidate=actual.clone();
            } else if group==0 && candidate["feature"]!=actual["feature"] {
                candidate["feature"]=Value::Null;
                extra=u32::MAX;
            } else if group==2 {
                let fields=candidate["fields"].as_array_mut().unwrap();
                let more=&actual["fields"].as_array().unwrap()[fields.len()..];
                extra=more.len() as u32;
                fields.extend_from_slice(more);
                if extra>0 {assert_eq!(candidate["typography_fields"].as_array().unwrap(),more);}
            }
            assert_eq!(candidate,*actual);
            expected.extend([slot as u32,extra]);
        }
        index+=rows.len();
    }
    (args,expected)
}

fn main(){
    std::fs::write("features.bin",[]).unwrap();
    refresh_is_append_only_preserving_base_table_ids_across_all_catalogues();
    let mut table:Value=serde_json::from_slice(&std::fs::read(concat!(env!("RUST_TREE"),"/scene/tables/scene.json")).unwrap()).unwrap();
    let mut file=File::create("catalogue.bin").unwrap();
    let mut seed=764u32;
    for round in 0..4 {
        if round==3 {
            table["version"]=Value::Null;
            table["native_version"]=Value::Null;
            table["vector_version"]=Value::from(u64::MAX);
            table["admission_vector_version"]=Value::from(1u64<<40);
        }
        if round!=0 {
            for group in GROUPS {
                let rows=table[group].as_array_mut().unwrap();
                if round>=2 {rows.clear();continue;}
                seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let rotate=seed as usize%rows.len();
                rows.rotate_left(rotate);
            }
        }
        for (mode,flavor) in [(0,0),(1,0),(2,0),(2,1),(2,2),(2,3)] {
            let (a,b)=packet(&table,mode,flavor);
            for v in [a,b] {
                file.write_all(&(v.len() as u32).to_le_bytes()).unwrap();
                for n in v {file.write_all(&n.to_le_bytes()).unwrap();}
            }
        }
    }
}

include!(concat!(env!("TMPDIR"),"/refresh_index.rs"));
fn observe(rows:&[Value],flags:[bool;5],with:&[&str],without:&[&str]){
    let mut f=std::fs::OpenOptions::new().create(true).append(true).open("features.bin").unwrap();
    let mut put=|n:u32|f.write_all(&n.to_le_bytes()).unwrap();
    put(flags.into_iter().enumerate().fold(0,|mask,(i,v)|mask|((v as u32)<<i)));
    put(rows.len() as u32);
    for r in rows{
        let tag=match r["feature"].as_str(){
            Some("images")=>1,Some("native")=>2,Some("admission")=>3,Some("vectors")=>4,
            Some("tier2_text")=>5,Some("sdui")=>6,_=>0,
        };
        put(tag|((r["sparse_extension"]==true) as u32)<<8|((r["name"]=="Refresh") as u32)<<9);
    }
    for list in [with,without]{
        put(list.len() as u32);
        for &name in list{put(rows.iter().position(|v|v["name"]==name).unwrap() as u32)}
    }
}
