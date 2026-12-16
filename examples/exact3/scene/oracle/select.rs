use std::env;
use serde_json::Value;
use std::io::Write;
use std::fs::File;
include!(concat!(env!("TMPDIR"),"/vectors.rs"));

const GROUPS:[&str;6]=["roles","kinds","tables","records","vector_kinds","observations"];
const VERSIONS:[&str;9]=["version","core_version","typography_version","native_version","admission_version",
    "vector_version","typography_vector_version","native_vector_version","admission_vector_version"];
include!("adapter/schema.rs");
fn packet(table:&Value,mode:u32,flavor:u32)->(Vec<u32>,Vec<u8>,Vec<u32>) {
    let flag=|i:u32|flavor&(1u32<<i)!=0;
    let runtime=Runtime{admission:flag(0),native:flag(1),typography:flag(2),images:flag(3),vectors:flag(4),tier2_text:flag(5)};
    let output=match mode {
        5=>runtime.reader_table(table.clone()),
        4=>{let mut out=table.clone();runtime.filter(&mut out);out},
        3=>runtime.vectors(table),
        2=>vector_build::headers(table,flavor.into()),
        _=>vector_build::select(table,mode==1,flavor.into()),
    };
    let names=GROUPS.iter().flat_map(|key|table[key].as_array().unwrap()).map(|r|&r["name"]).collect::<Vec<_>>();
    let (args,raw)=arguments(table,mode,flavor);
    let mut expected=vec![];
    let version=|v:&Value| {
        let n=v.as_u64().unwrap_or_default();
        [u32::from(!v.is_null()),n as u32,(n>>32) as u32]
    };
    for key in &VERSIONS[..5] {expected.extend(version(&output[key]))}
    let mut index=0;
    for (group,key) in GROUPS.iter().enumerate() {
        let rows=table[key].as_array().unwrap();
        let answer=output[key].as_array().unwrap();
        expected.push(answer.len() as u32);
        for actual in answer {
            let mut slot=rows.iter().position(|r|if group>=4 {r==actual} else {r["name"]==actual["name"]}).unwrap()+index;
            let mut extra=0;
            let mut candidate=rows[slot-index].clone();
            if group==1 && candidate!=*actual {
                let v=table["vector_kinds"].as_array().unwrap().iter().position(|r|r==actual).unwrap();
                slot=names.len()-table["observations"].as_array().unwrap().len()-table["vector_kinds"].as_array().unwrap().len()+v;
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
    (args,raw,expected)
}

#[cfg(not(compare_schema))]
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
        let mut choices=vec![(0,0),(1,0),(2,0),(2,1),(2,2),(2,3)];
        if round==0 {for mask in [0,1,2,4,8,16,31,32,63] { for mode in 3..6{choices.push((mode,mask))} }}
        for (mode,flavor) in choices {
            let (a,raw,b)=packet(&table,mode,flavor);
            file.write_all(&(raw.len() as u32).to_le_bytes()).unwrap();
            file.write_all(&raw).unwrap();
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

#[cfg(compare_schema)]
include!(concat!(env!("TMPDIR"),"/abi/scene.rs"));

#[cfg(compare_schema)]
fn main(){
    let n:usize=std::env::args().nth(1).map(|v|v.parse().unwrap()).unwrap_or(1_000_000);
    let mut t=serde_json::json!({
        "version":1,"core_version":2,"typography_version":3,"native_version":4,"admission_version":5,
        "vector_version":6,"typography_vector_version":7,"native_vector_version":8,"admission_vector_version":9,
        "roles":[{"name":"image","feature":"images"}],"kinds":[{"name":"img"}],
        "tables":[{"name":"T","fields":[],"typography_fields":[["n","u32"]]}],
        "records":[{"name":"R","feature":"native"}],"observations":["focus",{"name":"naturalSize","feature":"images"}],
        "vector_kinds":[{"name":"img","extra":1},{"name":"img","extra":2}]
    });
    let mut seed=347u32;
    let mut out=[0;64];
    for i in 0..n {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mode=(i%6) as u32;
        let flavor=if mode<3{seed>>30}else{(seed>>16)&63};
        t["tables"][0]["feature"]=Value::from(["native","vectors","admission","tier2_text","images","sdui","", "vectors\0"][(seed>>8) as usize%8]);
        t["roles"][0]["name"]=Value::from(["image","Image","image\0",""][i/6%4]);
        t["kinds"][0]["name"]=Value::from(["img","imgx","🌍","img\0"][i/24%4]);
        t["vector_kinds"][0]["name"]=Value::from(["img","imgx","🌍","img\0"][i/96%4]);
        t["vector_version"]=Value::from((u64::from(seed)<<32)|i as u64);
        let (words,names,expected)=packet(&t,mode,flavor);
        let used=ffi::scene_vector_select(&words,&names,&mut out).unwrap();
        assert_eq!(used,expected.len() as i64,"{i} {mode} {flavor}");
        assert_eq!(&out[..used as usize],expected,"{i} {mode} {flavor}");
    }
    println!("{n} generated vector and runtime schema selections matched");
}
