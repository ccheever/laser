// Lossless transport for already decoded Value arguments in the CLI.
use serde_json::Value;
pub fn put(b: &mut Vec<u8>, s: &str) {
    b.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
    b.extend(s.as_bytes());
}
pub fn pack(b:&mut Vec<u8>,v:&Value) {
    let start=b.len();
    b.extend([0;5]);
    let tag=match v {
        Value::Null=>0,
        Value::String(s)=>{ b.extend(s.as_bytes()); 1 },
        Value::Array(xs)=>{ for x in xs {pack(b,x)} 2 },
        Value::Object(m)=>{ for (k,x) in m {put(b,k);pack(b,x)} 3 },
        Value::Number(n)=>{ b.extend(n.to_string().bytes()); 4 },
        Value::Bool(x)=>5+u8::from(*x),
    };
    let size=u32::try_from(b.len()-start-5).unwrap();
    b[start]=tag;
    b[start+1..start+5].copy_from_slice(&size.to_le_bytes());
}
// The ABI admits duplicate keys here because the source is a slice, not a map.
pub fn files(files:&[(String,String,String)])->Vec<u8>{
    let mut b=vec![3,0,0,0,0];
    for (p,_,d) in files {
        put(&mut b,p);
        b.push(1);
        put(&mut b,d);
    }
    let n=u32::try_from(b.len()-5).unwrap();
    b[1..5].copy_from_slice(&n.to_le_bytes());
    b
}
