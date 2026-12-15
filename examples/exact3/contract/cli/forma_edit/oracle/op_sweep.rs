#[path="abi/forma_edit.rs"] mod k;
mod fe_packet {include!("packet.rs");}
include!("op_bodies.rs");

fn main(){
    let mut seed=0x684cdcf7u32;
    let mut pick=|n:usize|{
        seed^=seed<<13;seed^=seed>>17;seed^=seed<<5;
        seed as usize % n
    };
    let tags=["set-dial","set-token","unset-token-when","add-token","rename-token","remove-token",
        "add-axis-value","add-axis","set-param","unset-param","remove-axis-value","restore",""];
    let keys=["name","value","file","axis","when","kind","meta","whens","before","comment","under","values","from","to","op"];
    let values=[json!(""),json!("é🌿"),json!(null),json!(0),json!(-1.25),json!(true),json!({}),json!([]),
        json!([{"axis":"a","value":"b"}]),json!(["a","b"]),json!([null]),json!([{"value":"q","comment":5}])];
    let standard=json!({"name":"n","value":"v","axis":"a","from":"a","to":"b","when":[{"axis":"a","value":"t"}],
        "meta":["x=y"],"whens":[{"value":"w","when":[]}],"values":["a","b"],"under":"scheme=dark"});
    let mut dst=vec![0;4096];
    let mut counts=[0u32;2];
    for i in 0..1_000_000 {
        let mut items=Vec::new();
        for _ in 0..1+pick(3){
            let mut op=standard.clone();
            op["op"]=json!(tags[pick(tags.len())]);
            for _ in 0..pick(5){
                let key=keys[pick(keys.len())];
                if pick(4)==0{op.as_object_mut().unwrap().remove(key);}
                else{op[key]=values[pick(values.len())].clone();}
            }
            items.push(op);
        }
        let v=Value::Array(items);
        let design=if pick(2)==0{"app.forma"}else{"é\n"};
        let expected=parse_ops(&v,design);
        counts[expected.is_err() as usize]+=1;
        let (data,answer)=encode(&v,design,&expected);
        let n=k::cli_parse_ops(&data,design.as_bytes(),&mut dst).unwrap();
        assert_eq!(n,answer.len() as i64,"case {i} {v}");
        assert_eq!(&dst[..n as usize],answer,"case {i} {v}");
    }
    println!("{} accepted, {} refused",counts[0],counts[1]);
}
