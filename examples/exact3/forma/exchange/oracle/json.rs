fn json_wire(v:&serde_json::Value,out:&mut Vec<u8>){
    use serde_json::Value::*;
    let start=out.len();u(out,0);u(out,0);
    let tag:u32=match v{
        Array(a)=>{for x in a{json_wire(x,out)}1}
        Object(o)=>{
            for (name,x) in o{
                u(out,5);
                u(out,(out.len()+4+name.len()) as u32);out.extend(name.as_bytes());
                json_wire(x,out)
            }
            3
        }
        String(s)=>{out.extend(s.as_bytes());6}
        Bool(true)=>8,Bool(false)=>12,Null=>7,
        Number(n)=>if let Some(x)=n.as_u64(){out.extend(x.to_le_bytes());9}
            else if let Some(x)=n.as_i64(){out.extend(x.to_le_bytes());10}
            else{out.extend(n.as_f64().unwrap().to_le_bytes());11}
    };
    let end=out.len() as u32;
    out[start..start+4].copy_from_slice(&tag.to_le_bytes());
    out[start+4..start+8].copy_from_slice(&end.to_le_bytes())
}
fn json_answer(s:&str,prefix:bool)->Vec<u8>{
    let mut b=vec![];
    match serde_json::from_str::<serde_json::Value>(s){
        Ok(v)=>{u(&mut b,0);json_wire(&v,&mut b)}
        Err(e)=>{u(&mut b,1);if prefix{b.extend(b"not JSON: ")}b.extend(e.to_string().as_bytes())}
    }
    b
}
fn document(i:usize,gen:&mut impl FnMut()->usize)->String{
    const ATOMS:&[&str]=&["null","true","false","123","-0","0.001e-22","1e999","-9223372036854775809",
        "[{},null]","18446744073709551615","\"\\uD83D\\uDE00\"","\"\\ud800\"","\"\\u0000\"","\"字\"","\"\\n\\\"\"","\"\n\"","1e-10000"];
    let t=ATOMS[gen()%ATOMS.len()];
    if i%2048<3{
        let n=126+i%2048;
        return format!("{}{t}{}","[".repeat(n),"]".repeat(n))
    }
    if i%7==0{return format!("{{\"z\":{t},\"a\":[1, \"ß\"],\"\\u007A\":{}}}",ATOMS[gen()%ATOMS.len()])}
    if i%7==1{return format!("[{t},-{}{}.{:09}e{}]",gen(),gen(),gen(),gen()%317)}
    if i%7==2{return format!("{{\"k\":{{\"x\":{t},\"a\":[{},0]}}}}",ATOMS[gen()%ATOMS.len()])}
    let bits=["\t","\n"," ","\r","t","n","f","😀","\\u","\\udc00","\\x","\\u01","\"","\"x\":","\\","[","]","{","}",":",",","-","1","0","+",".","E","/",t,"\0"];
    let mut s=["","[","{\"a\":","\"","{\n ","[1,\r\n","{\"x\":3,","[\"\\u","-0."][gen()%9].to_string();
    for _ in 0..gen()%19{s.push_str(bits[gen()%bits.len()])}
    s
}
