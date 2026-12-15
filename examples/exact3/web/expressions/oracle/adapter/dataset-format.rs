extern crate expr_k;
use exact_plan::Value;

pub(super) fn text(value:&Value) -> Option<Option<String>> {
    let (wrapped,v)=match value {
        Value::Option(Some(v))=>(true,&**v),
        _=>(false,value),
    };
    let (tag,bits,s)=match v {
        Value::Unit=>(0,0,""),
        Value::Bool(b)=>(1,*b as u64,""),
        Value::Number(n)=>(2,n.to_bits(),""),
        exact_plan::str_value!()=>(3,0,v.as_str().unwrap()),
        Value::List(_)=>(4,0,""),
        Value::Record(_)=>(5,0,""),
        Value::Option(None)=>(6,0,""),
        Value::Option(Some(_))=>(7,0,""),
    };
    let mut buf=vec![0;s.len().max(64)];
    match self::expr_k::web_dataset_text(tag,wrapped,bits,s.as_bytes(),&mut buf).unwrap() {
        -5=>None,
        -4=>Some(None),
        n=>{
            buf.truncate(usize::try_from(n).unwrap());
            Some(Some(String::from_utf8(buf).unwrap()))
        }
    }
}
