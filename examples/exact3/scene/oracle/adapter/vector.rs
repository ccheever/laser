use serde_json::Value;

pub fn select(table:&Value,enabled:bool,flavor:u64)->Value {
    project(table,u32::from(enabled),flavor)
}

pub fn headers(table:&Value,flavor:u64)->Value {
    project(table,2,flavor)
}

const GROUPS:[&str;6]=["roles","kinds","tables","records","vector_kinds","observations"];
const VERSIONS:[&str;9]=["version","core_version","typography_version","native_version",
        "admission_version","vector_version","typography_vector_version","native_vector_version","admission_vector_version"];

// SCHEMA

pub(super) fn project(table:&Value,mode:u32,flavor:u64)->Value {
    let rows=GROUPS.iter().flat_map(|key|table[key].as_array().unwrap()).collect::<Vec<_>>();
    let (packet,names)=arguments(table,mode,u32::try_from(flavor).unwrap());
    let mut result=vec![0;packet.len()];
    let used=scene_k::ffi::scene_vector_select(&packet,&names,&mut result).unwrap();
    let mut data=result[..usize::try_from(used).expect("vector schema")].iter().copied();
    let mut out=table.clone();
    for key in &VERSIONS[..5] {
        let present=data.next().unwrap();
        let value=u64::from(data.next().unwrap())|(u64::from(data.next().unwrap())<<32);
        if present!=0 {out[key]=value.into();}
    }
    for key in GROUPS {
        let mut group=vec![];
        for _ in 0..data.next().unwrap(){
            let mut item=rows[data.next().unwrap() as usize].clone();
            match data.next().unwrap(){
                u32::MAX=>item["feature"]=Value::Null,
                0=>{},
                n=>{
                    let more=&item["typography_fields"].as_array().unwrap()[..n as usize];
                    let more=more.to_vec();
                    item["fields"].as_array_mut().unwrap().extend(more);
                }
            }
            group.push(item);
        }
        out[key]=Value::Array(group);
    }
    assert_eq!(data.next(),None);
    out
}
