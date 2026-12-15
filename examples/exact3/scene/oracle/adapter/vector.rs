use serde_json::Value;

pub fn select(table:&Value,enabled:bool,flavor:u64)->Value {
    project(table,u32::from(enabled),flavor)
}

pub fn headers(table:&Value,flavor:u64)->Value {
    project(table,2,flavor)
}

// Intern schema names and lend immutable row handles. K supplies every
// selection, version, replacement and field suffix in order.
fn project(table:&Value,mode:u32,flavor:u64)->Value {
    const GROUPS:[&str;5]=["roles","kinds","tables","records","vector_kinds"];
    const VERSIONS:[&str;9]=["version","core_version","typography_version","native_version",
        "admission_version","vector_version","typography_vector_version","native_vector_version","admission_vector_version"];
    let rows=GROUPS.iter().flat_map(|key|table[key].as_array().unwrap()).collect::<Vec<_>>();
    let mut packet=vec![mode,u32::try_from(flavor).unwrap()];
    for key in VERSIONS {
        let n=table[key].as_u64().unwrap_or_default();
        packet.extend([u32::from(!table[key].is_null()),n as u32,(n>>32) as u32]);
    }
    for key in GROUPS {
        let group=table[key].as_array().unwrap();
        packet.push(group.len() as u32);
        for row in group{
            let name=rows.iter().position(|v|v["name"]==row["name"]).unwrap();
            let feature=match row["feature"].as_str(){
                Some("vectors")=>1,Some("admission")=>2,Some("native")=>3,_=>0,
            };
            let width=row["typography_fields"].as_array().map_or(0,Vec::len);
            packet.extend([name as u32,feature,width as u32,(row["name"]=="image") as u32]);
        }
    }
    let mut result=vec![0;packet.len()];
    let used=scene_k::ffi::scene_vector_select(&packet,&mut result).unwrap();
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
