// Encode the evaluator's value loan in prefix order. The provider
// reads the original binary64 bits, with no float round trip.
fn key_wire(key:&Value)->Vec<u8> {
    fn encode(key:&Value,out:&mut Vec<u8>){
        match key {
            Value::Number(x)=>{out.push(0);out.extend(x.to_bits().to_le_bytes());},
            Value::Bool(v)=>out.extend([1,u8::from(*v)]),
            Value::InlineStr(_)|Value::HeapStr(_)=>{
                let text=key.as_str().unwrap();
                out.push(2);
                out.extend(u32::try_from(text.len()).unwrap().to_le_bytes());
                out.extend(text.as_bytes());
            }
            Value::Option(None)=>out.push(3),
            Value::Unit=>out.push(4),
            Value::Option(Some(v))=>{out.push(5);encode(v,out);},
            Value::Record(items)|Value::List(items)=>{
                out.push(if matches!(key,Value::Record(_)){13}else{14});
                out.extend(u32::try_from(items.len()).unwrap().to_le_bytes());
                for v in items.iter(){encode(v,out);}
            }
        }
    }
    let mut out=Vec::new();
    encode(key,&mut out);
    out
}
