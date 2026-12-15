use super::{gltf_document, gltf_json, hex};
use gltf_json::Json;
include!("messages.rs");

fn tape(j: &Json, key: &str, t: &mut Vec<u32>, text: &mut Vec<u8>) {
    let p=t.len();
    let start=text.len() as u32;
    text.extend_from_slice(key.as_bytes());
    t.extend([0,0,start,text.len() as u32,0,0]);
    t[p]=match j {
        Json::Null=>0,
        Json::Bool(b)=>1+u32::from(*b),
        Json::Number(n)=>{
            t[p+4]=n.to_bits() as u32;
            t[p+5]=(n.to_bits()>>32) as u32;
            3
        },
        Json::Text(s)=>{
            t[p+4]=text.len() as u32;
            text.extend_from_slice(s.as_bytes());
            t[p+5]=text.len() as u32;
            4
        },
        Json::List(list)=>{
            t[p+4]=list.len() as u32;
            for v in list { tape(v,"",t,text); }
            5
        },
        Json::Object(rows)=>{
            t[p+4]=rows.len() as u32;
            for (k,v) in rows { tape(v,k,t,text); }
            6
        },
    };
    t[p+1]=t.len() as u32;
}

fn sample(mode:&str, bytes:&[u8]) {
    let mut t=vec![0;6];
    let mut text=Vec::new();
    let mut bin=Vec::new();
    let result=if mode=="json" { gltf_json::parse(bytes) } else {
        gltf_document::read(bytes).map(|(j,b)| { bin.extend_from_slice(&b); j })
    };
    let status=match result {
        Ok(j)=>{tape(&j,"",&mut t,&mut text);0},
        Err(e)=>MESSAGES.iter().position(|&v| v==e).unwrap_or_else(||panic!("{e}")),
    };
    println!("{mode} {status} {} {} {} {}",hex(bytes),
             hex(&t.into_iter().flat_map(u32::to_le_bytes).collect::<Vec<_>>()),hex(&text),hex(&bin));
}

fn glb(parts:&[(&[u8;4],&[u8])])->Vec<u8>{
    let mut b=b"glTF\x02\0\0\0\0\0\0\0".to_vec();
    for &(id,data) in parts {
        b.extend((data.len() as u32).next_multiple_of(4).to_le_bytes());
        b.extend(id);
        b.extend(data);
        while b.len()%4!=0 { b.push(32); }
    }
    let n=b.len() as u32;
    b[8..12].copy_from_slice(&n.to_le_bytes());
    b
}

pub fn harvest(){
    for v in [
        r#"{"x":[null,true,false,-0.0,1.25e-3,{"猫":"\uD83D\uDC08"}],"a":[]}"#,
        "", "null", "tru", "fal", "no", "[", "[1", "[1,]", "[]x", " 0\t\r\n", "01",
        "1.", "1e-", "-", "-01", "5e-324", "1e309", "1e-500", "9007199254740993",
        r#"{"a":0,"\u0061":1}"#, r#"{"x"}"#, r#"{"x":{},"y":true,}"#,
        r#""\"\\\/\b\f\r\n\t\u0021\u+041""#, r#""\uD800""#, r#""\uD800\u0000""#,
        r#""\uD800\u"#, r#""\uD800\uZ000""#, r#""\uDFFF""#, r#""\u123"#,
        r#""\u12zz""#, "\"\n\"", "\"\\", "\"", "\"\\q\"", "{}", "[0,2E+02]",
    ] { sample("json",v.as_bytes()); }
    sample("json",b"\"\xff\"");
    for depth in [64,65] {
        sample("json",format!("{}0{}","[".repeat(depth),"]".repeat(depth)).as_bytes());
    }
    for (s,n) in [("AQI=",2),("AA==",1),("YWJj",3),("",0),("AQI",2),("AA=A",0),
                  ("AB==",1),("AAB=",2),("A$==",1),("====",1),("AA==AQI=",3),("AQI=",3)] {
        sample("uri",format!(r#"{{"buffers":[{{"uri":"data:application/octet-stream;base64,{s}","byteLength":{n}}}]}}"#).as_bytes());
    }
    for s in ["{}", "?",r#"{"buffers":[]}"#, r#"{"buffers":[{}]}"#, r#"{"buffers":[{"uri":"file:"}]}"#,
        r#"{"buffers":[{"uri":"data:application/gltf-buffer;base64,AA==","byteLength":-1}]}"#,
        r#"{"buffers":[{"uri":"data:application/gltf-buffer;base64,AA==","byteLength":1.0}]}"#] {
        sample("uri",s.as_bytes());
    }
    let json=&b"{\"buffers\":[{\"byteLength\":1}]}"[..];
    let good=glb(&[(b"JSON",json),(b"BIN\0",b"\x01")]);
    sample("glb",&good);
    sample("glb",b"glTF");
    for (i,x) in [(4,1),(8,0),(12,1),(12,252),(16,88)] {
        let mut v=good.clone(); v[i]=x; sample("glb",&v);
    }
    for v in [glb(&[(b"JSON",json)]),glb(&[(b"BIN\0",b"")]),
              glb(&[(b"JSON",json),(b"JSON",json)]),glb(&[(b"JSON",json),(b"BIN\0",b"")]),
              glb(&[(b"JSON",json),(b"JUNK",b""),(b"BIN\0",b"abcd")]),
              glb(&[(b"JSON",json),(b"BIN\0",b"abcde")]),
              glb(&[(b"JSON",b"{}"),(b"BIN\0",b"")]),
              glb(&[(b"JSON",b"{\"buffers\":[]}"),(b"BIN\0",b"")])] { sample("glb",&v); }
    let mut v=good.clone();
    v.push(1);
    let len=v.len() as u32;
    v[8..12].copy_from_slice(&len.to_le_bytes());
    sample("glb",&v);
}
