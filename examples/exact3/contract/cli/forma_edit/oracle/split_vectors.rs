#[test]
fn fe_boundary_inputs() {
    use crate::fe_packet::{pack,put};
    use std::io::Write;
    let mut f=std::fs::File::create(std::env::var_os("FE_SPLIT").unwrap()).unwrap();
    let valid=json!({"op":"set-row","at":{"line":1,"col":u32::MAX},"file":"f","row":"color","value":"a\n","sha256":"abc"});
    let mut cases=vec![json!(null),json!([]),json!([null,{},{"op":"set-token"}]),json!([valid.clone()]),
        json!([{"op":"set-state","node":null}]),json!([{"op":"unset-state","node":{}}]),
        json!([{"op":"set-state","style":"S","state":"::hover"}]),
        json!([{"op":"set-state","style":"S","state":"active","row":"color","value":true}]),
        json!([{"op":"unset-state","style":"S","state":":disabled","row":"color"}]),
        json!([{"op":"set-state","style":"S","state":"focus-visible","row":"x","value":4}]),
        json!([{"op":"set-row","style":"S","row":"opacity","value":0.2}]),
        json!([{"op":"set-row","style":"S","state":"checked","row":"color","value":"s"}]),
        json!([{"op":"add-param","component":"C","name":"abc","kind":"length","default":"x","attrs":{"step":1}},{"op":"set-token"},{"op":"remove-param","component":"C","name":"abc","file":"a"}]),
        json!([{"op":"remove-param"}]),json!([{"op":"add-param"}]),
        json!([{"op":"remove-param","component":"C","name":"a","file":0}])];
    for (k,v) in [("style",json!("S")),("file",json!(null)),("file",json!(3)),("sha256",json!(null)),("at",json!(null)),("at",json!({"line":0,"col":1})),("at",json!({"line":4294967296u64,"col":1})),("at",json!({"line":1.0,"col":1})),("state",json!(":hover")),("state",json!(null)),("state",json!("other")),("value",json!({}))]{
        let mut row=valid.clone();row[k]=v;cases.push(json!([row]));
    }
    for input in cases {
        let mut data=Vec::new();pack(&mut data,&input);
        let mut ans=Vec::new();
        let b=&mut ans;
        fn opt(b:&mut Vec<u8>,x:Option<&str>){if let Some(s)=x{put(b,s)}else{b.extend(u32::MAX.to_le_bytes())}}
        match split(&input){
            Err(e)=>{b.push(1);b.extend(e["message"].as_str().unwrap().bytes())},
            Ok((rest,ops))=>{
                b.push(0);
                if let Some(xs)=input.as_array(){
                    let mut todo=ops.into_iter();
                    let mut rest=rest.as_array().unwrap().iter().peekable();
                    for x in xs{
                        if rest.peek()==Some(&x){b.push(0);rest.next();continue}
                        let (file,op)=todo.next().unwrap();
                        match op {
                            ContractOp::SetState{style,state,row,value} if x["op"]=="set-row"=>{
                                b.push(3);put(b,&row);opt(b,Some(&state));put(b,&value);opt(b,Some(&style))
                            }
                            ContractOp::SetState{style,state,row,value}=>{
                                b.push(1);put(b,&style);put(b,&state);put(b,&row);put(b,&value)
                            }
                            ContractOp::UnsetState{style,state,row}=>{b.push(2);put(b,&style);put(b,&state);put(b,&row)}
                            ContractOp::SetStyleRow{style,row,value}=>{b.push(3);put(b,&row);opt(b,None);put(b,&value);opt(b,Some(&style))}
                            ContractOp::SetRowAt(r)=>{
                                b.push(3);put(b,&r.row);opt(b,r.state.as_deref());put(b,&r.value);opt(b,None);
                                b.extend(r.line.to_le_bytes());b.extend(r.col.to_le_bytes());put(b,&r.sha256)
                            }
                            ContractOp::AddParam(p)=>{
                                b.push(4);for s in [p.component,p.name,p.kind,p.default]{put(b,&s)}
                                b.extend((p.attrs.len() as u32).to_le_bytes());
                                for (k,v) in p.attrs{put(b,&k);put(b,&v)}
                            }
                            ContractOp::RemoveParam{component,name}=>{b.push(5);put(b,&component);put(b,&name)}
                        }
                        opt(b,file.as_deref());
                    }
                    assert!(todo.next().is_none() && rest.next().is_none());
                }else{b.push(255)}
            }
        }
        writeln!(f,"{}",json!([data,ans])).unwrap();
    }
}
