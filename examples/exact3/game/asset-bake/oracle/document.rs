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

fn access(s:&str, b:&[u8]) {
    let j=gltf_json::parse(s.as_bytes()).unwrap();
    let code=|e:&str| MESSAGES.iter().position(|&v|v==e).unwrap() as u32;
    let mut words=Vec::new();
    match super::gltf_accessor::Accessor::read(&j,b,0) {
        Err(e)=>words.push(code(e)),
        Ok(a)=>{
            words.extend([0,a.count as u32,a.components as u32,a.kind as u32,u32::from(a.normalized)]);
            for i in 0..a.count.min(4) {
                words.push(a.index(i));
                match a.vector(i) {
                    Ok(v)=>{ words.push(0); words.extend(v.map(f32::to_bits)); },
                    Err(e)=>words.push(code(e)),
                }
                for k in 0..=a.components {
                    match a.component(i,k) {
                        Ok(v)=>words.extend([0,v.to_bits()]),
                        Err(e)=>words.push(code(e)),
                    }
                }
            }
        }
    }
    println!("access {} {} {}",hex(s.as_bytes()),hex(b),hex(&words.into_iter().flat_map(u32::to_le_bytes).collect::<Vec<_>>()));
}

pub fn accessors() {
    access("{}", &[]);
    access(r#"{"accessors":[]}"#,&[]);
    let bin:Vec<u8>=(0..64).map(|i|[128,255,127,0,0,0,128,127][i%8]).collect();
    for kind in [5120,5121,5122,5123,5124,5125,5126] {
        for normalized in [true,false] {
            access(&format!(r#"{{"bufferViews":[{{"buffer":0,"byteLength":64}}],"accessors":[{{"componentType":{kind},"type":"VEC4","count":4,"normalized":{normalized},"bufferView":0}}]}}"#),&bin);
        }
    }
    for attr in [
        r#""componentType":5126,"type":"MAT4","count":1"#,
        r#""componentType":5123,"type":"VEC2","count":0"#,
        r#""componentType":5123,"type":"VEC3","count":33554433"#,
        r#""componentType":5123,"type":"SCALAR","normalized":2,"count":1"#,
        r#""componentType":5126,"type":"VEC5","count":1"#,
        r#""componentType":5126,"type":"SCALAR","count":4,"bufferView":0,"byteOffset":1"#,
        r#""componentType":5126,"type":"SCALAR","count":17,"bufferView":0"#,
    ] {
        access(&format!(r#"{{"bufferViews":[{{"buffer":0,"byteLength":64}}],"accessors":[{{{attr}}}]}}"#),&bin);
    }
    for (buffer,n,stride) in [(1,16,0),(0,65,0),(0,64,3),(0,64,256),(0,64,4),(0,64,16)]{
        access(&format!(r#"{{"bufferViews":[{{"buffer":{buffer},"byteLength":{n},"byteStride":{stride}}}],"accessors":[{{"componentType":5126,"type":"VEC3","count":4,"bufferView":0}}]}}"#),&bin);
    }
    let sparse=r#"{"bufferViews":[{"buffer":0,"byteLength":2},{"buffer":0,"byteOffset":2,"byteLength":2}],"accessors":[{"componentType":5121,"type":"SCALAR","count":4,"sparse":{"count":2,"indices":{"componentType":5121,"bufferView":0},"values":{"bufferView":1}}}]}"#;
    for b in [[0,2,3,4],[1,1,3,4],[1,4,3,4],[2,1,3,4]] {access(sparse,&b);}
    for v in [sparse.replace("5121","5120"),sparse.replace(":2,",":5,"),sparse.replace("2}", "2,\"byteStride\":4}")] {access(&v,&bin);}
}

fn budget(s:&str,nodes:usize,base:usize,limit:usize) {
    let j=gltf_json::parse(s.as_bytes()).unwrap();
    let mut b=super::budget::Budget::new(base);
    b.limit=limit;
    let (tag,code,location)=match b.preflight(&j,&[],nodes) {
        Ok(())=>(0,0,"".to_string()),
        Err(e)=>{
            let tag=["A-model","A-model-animation-limit","A-model-clip-name","A-model-sampler","A-model-keys","A-model-marker"]
                .iter().position(|&x|x==e.id).unwrap();
            let (location,reason)=e.message.split_once(": ").unwrap_or(("",&e.message));
            let code=MESSAGES.iter().position(|&x|x==reason).unwrap();
            (tag,code,location.to_string())
        }
    };
    println!("budget {nodes} {base} {limit} {} {tag} {code} {} {}",b.spent(),hex(s.as_bytes()),hex(location.as_bytes()));
}

pub fn budgets(){
    let s=r#"{"accessors":[{"componentType":5126,"type":"SCALAR","count":2}],"animations":[{"name":"run","samplers":[{"input":0}],"channels":[{"sampler":0}],"extras":{"exact":{"markers":[{"name":"out"}]}}}]}"#;
    for limit in [0,1,48,49,72,73,75,76,187,188,211,212,214,215,216] {
        budget(s,2,1,limit);
    }
    for bad in [
        s.replace("\"run\"","true"),s.replace("\"out\"","null"),
        s.replace("\"sampler\":0","\"sampler\":1"), s.replace("\"sampler\":0","\"sampler\":false"),
        s.replace("\"input\":0","\"input\":5"), s.replace("\"input\":0","\"input\":null"),
        s.replace("\"count\":2","\"count\":0"),s.replace("\"markers\"","\"ignored\""),
        s.replace("\"channels\"","\"other\""),s.replace("\"samplers\"","\"other\""),
        s.replace("[{\"name\":\"out\"}]","true"),
    ] {budget(&bad,1,0,134217728);}
    for j in ["{}","{\"animations\":true}","{\"animations\":[null]}"] {budget(j,0,0,134217728);}
}

// Probe the getter contracts independently of the preorder tree layout.
pub fn getters(){
    for value in ["null","true","false","0","-0.0","1.25","-3","4294967295","4294967296","1e60",
        r#""🚲""#,r#""name""#,"[]","[2,4]","[null]","[2,3,4]","[1.5,true]",r#"{"x":1}"#]{
        let raw=format!("{{\"prop\":{value}}}");
        let root=gltf_json::parse(raw.as_bytes()).unwrap();
        for field in ["absent","prop"]{
            let j=root.get(field);
            let mut v=vec![j.absent()as u32];
            let text=j.text();
            v.push(text.is_ok()as u32);
            for result in [j.list(),j.optional_list()]{v.push(result.map_or(u32::MAX,|a|a.len()as u32));}
            for result in [j.index(),j.index_or(123)]{
                v.extend([result.is_ok()as u32,result.unwrap_or_default()as u32]);
            }
            for result in [j.float(),j.float_or(-1.0)]{v.push(result.map_or(u32::MAX,f32::to_bits));}
            v.push(j.flag().map_or(u32::MAX,|b|b as u32));
            v.push(j.at(1).is_ok()as u32);
            let floats=j.floats([2.25,-3.0]);
            v.push(floats.is_ok()as u32);
            v.extend(floats.unwrap_or_default().map(f32::to_bits));
            println!("getter {} {} {} {}",hex(raw.as_bytes()),hex(field.as_bytes()),
                hex(&v.into_iter().flat_map(u32::to_le_bytes).collect::<Vec<_>>()),hex(text.unwrap_or_default().as_bytes()));
        }
    }
}
