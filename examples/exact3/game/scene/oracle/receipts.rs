use exact_game_core::data::refusal::{Argument as ReceiptArg,Refusal as Receipt};
include!(env!("REFUSAL_SOURCE"));

fn receipt(data:&mut Vec<u8>,fragment:exact_game_core::data::refusal::Fragment){
    let text=fragment.to_string();
    let r:Receipt=fragment.data;
    let mut payload=vec![];
    let mut fields=vec![];
    for arg in &r.arguments {
        let mut span=|v:&[u8]|{
            let at=payload.len() as u64;
            payload.extend_from_slice(v);
            at|((v.len() as u64)<<32)
        };
        let bits=match arg {
            ReceiptArg::Unsigned(n)|ReceiptArg::Float64(n)=>*n,
            ReceiptArg::Float(f)=>u64::from(*f),
            ReceiptArg::Owned(s)=>span(s.as_bytes()),
            ReceiptArg::Text(s)=>span(s.as_bytes()),
            ReceiptArg::Nested(v)=>{
                let mut buf=vec![];
                v.write(|b|{buf.extend_from_slice(b); Ok::<_,()>(())}).unwrap();
                span(&buf[1..])
            },
            _=>unreachable!()
        };
        fields.push(bits);
    }
    let mut encoded=vec![];
    r.write(|b|{encoded.extend_from_slice(b); Ok::<_,()>(())}).unwrap();
    for v in [r.code[1..].parse().unwrap(),u32::try_from(fields.len()).expect("length exceeds the target format"),u32::try_from(payload.len()).expect("length exceeds the target format"),u32::try_from(encoded.len()).expect("length exceeds the target format")]{
        data.extend(v.to_le_bytes());
    }
    for v in fields {data.extend(v.to_le_bytes());}
    data.extend(payload);
    data.extend(encoded);
    data.extend((u32::try_from(text.len()).expect("length exceeds the target format")).to_le_bytes());
    data.extend(text.as_bytes());
}

fn receipts(){
    let mut rows=vec![];
    receipt(&mut rows,original::format(130,131));
    receipt(&mut rows,original::rate(130,131));
    receipt(&mut rows,original::unknown(12379813811603051520));
    receipt(&mut rows,original::evolve(12379813811603051520,"message"));
    receipt(&mut rows,original::params(12379813811603051520,12379813811603051521));
    receipt(&mut rows,original::row(12379813811603051520,131,12379813811603051522,"message"));
    receipt(&mut rows,original::hole(12379813811603051520,131,12379813811603051522,"message"));
    receipt(&mut rows,original::capacity(12379813811603051520,12379813811603051521,132));
    receipt(&mut rows,original::table(12379813811603051520,12379813811603051521,"message"));
    receipt(&mut rows,original::malformed("message"));
    receipt(&mut rows,original::spawn_part(12379813811603051520,"message"));
    receipt(&mut rows,original::spawn_params(12379813811603051520,12379813811603051521,12379813811603051522));
    receipt(&mut rows,original::spawn_key("west/灯".to_string()));
    receipt(&mut rows,original::spawn_key_used(12379813811603051520,12379813811603051521));
    receipt(&mut rows,original::spawn_room(12379813811603051520,131));
    receipt(&mut rows,original::spawn_column(12379813811603051520,12379813811603051521));
    receipt(&mut rows,original::spawn_row(12379813811603051520,131,12379813811603051522,"message"));
    receipt(&mut rows,original::missing("message","west/灯".to_string(),"west/灯".to_string()));
    receipt(&mut rows,original::spawn_room(0,u32::MAX));
    receipt(&mut rows,original::table(u64::MAX,0,""));
    receipt(&mut rows,original::format(0,9));
    emit("receipts",&rows,21);
}
