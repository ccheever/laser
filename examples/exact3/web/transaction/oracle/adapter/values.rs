pub(crate) fn tx_marshal(v:&Value,words:&mut Vec<u64>,text:&mut Vec<u8>){
    match v{
        Value::Unit=>words.extend([0,0]),
        Value::Bool(b)=>words.extend([1,u64::from(*b)]),
        Value::Number(n)=>words.extend([2,n.to_bits()]),
        exact_plan::str_value!()=>{
            words.extend([3,v.text().len() as u64]);
            text.extend(v.text().as_bytes());
        }
        Value::Option(None)=>words.extend([4,0]),
        Value::Option(Some(inner))=>{words.extend([5,0]);tx_marshal(inner,words,text);}
        Value::List(rows)|Value::Record(rows)=>{
            words.extend([if matches!(v,Value::List(_)){6}else{7},rows.len() as u64]);
            for item in rows.iter(){tx_marshal(item,words,text)}
        }
    }
}
