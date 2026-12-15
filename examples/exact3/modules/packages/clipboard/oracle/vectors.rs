use exact_pkg_clipboard::*;
use serde_json::{json,Value};

fn main(){
    let fixtures:Value=serde_json::from_str(include_str!("../vectors/sanitize.json")).unwrap();
    images(&fixtures);
    markup(&fixtures);
    println!("{}",json!(["identity",PACKAGE_ID,"writeText"]));
    println!("{}",json!(["limit",MAX_CLIPBOARD_BYTES]));
    println!("{}",json!(["schema",serde_json::to_string(&schema()).unwrap()]));
    let mut inputs=vec![vec![],b"123456789".to_vec(),(0..=255).collect()];
    for p in fixtures["png"].as_array().unwrap() {
        for c in p["chunks"].as_array().unwrap(){
            let mut v=c[0].as_str().unwrap().as_bytes().to_vec();
            let hex=c[1].as_str().unwrap();
            v.extend((0..hex.len()).step_by(2).map(|i|u8::from_str_radix(&hex[i..i+2],16).unwrap()));
            inputs.push(v);
        }
    }
    let mut seed=817u32;
    for n in [1,4,7,31,128]{
        inputs.push((0..n).map(|_|{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223); (seed>>24) as u8}).collect());
    }
    inputs.sort(); inputs.dedup();
    for v in inputs{println!("{}",json!(["crc",v,crc32_ieee(&v)]));}
}
fn hex(s:&str)->Vec<u8>{(0..s.len()).step_by(2).map(|i|u8::from_str_radix(&s[i..i+2],16).unwrap()).collect()}
fn chunk(kind:&[u8],data:&[u8])->Vec<u8>{
    let mut v=(data.len() as u32).to_be_bytes().to_vec();
    v.extend(kind);v.extend(data);
    v.extend(crc32_ieee(&v[4..]).to_be_bytes());v
}
fn png(v:&[u8]){
    use SanitizeError::*;
    let mut detail=0;
    let mut status=0;
    let answer=sanitize_png(v).unwrap_or_else(|e|{
        status=ffi::ExactClipboardStatus::of(&e) as i32;
        if let InvalidChunkType{chunk_type}|BadChunkCrc{chunk_type}|UnknownCriticalChunk{chunk_type}=e{
            detail=u32::from_le_bytes(chunk_type)
        }
        vec![]
    });
    println!("{}",json!(["png",v,status,detail,answer]));
}
fn images(fixtures:&Value){
    let sig=b"\x89PNG\r\n\x1a\n";
    for p in fixtures["png"].as_array().unwrap(){
        let mut v=p["signature"].as_str().map_or(sig.to_vec(),hex);
        for c in p["chunks"].as_array().unwrap(){
            v.extend(chunk(c[0].as_str().unwrap().as_bytes(),&hex(c[1].as_str().unwrap())));
            if c[2]=="bad-crc"{*v.last_mut().unwrap()^=1}
        }
        v.extend(hex(p["trailing"].as_str().unwrap_or("")));
        v.truncate(v.len()-p["truncate"].as_u64().unwrap_or(0) as usize);
        png(&v);
    }
    png(&[sig.as_slice(),b"\xff\xff\xff\xffIHDR\0\0\0\0"].concat());
    let mut image=sig.to_vec();
    for name in ALLOWED_PNG_CHUNKS.iter().filter(|&&n|n!=*b"IEND"){image.extend(chunk(name,b""))}
    for name in [b"zzzz",b"azAZ",b"IEND"] {image.extend(chunk(name,b""))}
    png(&image);
    for n in 0..=22 {png(&image[..n]);}
    for x in b"@AZ[\x60az{"{
        let mut i=image[..20].to_vec();i.extend(chunk(&[*x,b'a',b'z',b'Z'],b""));png(&i)
    }
}
fn markup(fixtures:&Value){
    use exact_module_doubles::{L1Reducer, ReducerInput, StepEnv};
    use exact_module_schema::Target;
    let env=StepEnv{now_ms:0,target:Target::Ios,provider:"default".into(),grants:Default::default(),binding:exact_module_door::Binding::Double};
    let html=|text:&str|{
        let clean=sanitize_html(text).unwrap();
        let (state,_)=ClipboardReducer.step(&ClipboardReducer.initial_state(),&ReducerInput::Call{
            request_id:1, operation:"writeHtml".into(),args:[("html".into(),json!(text))].into()
        },&env);
        println!("{}",json!(["html",text,clean,state.session["text"]]));
    };
    for v in fixtures["html"].as_array().unwrap(){html(v["input"].as_str().unwrap());}
    for s in ["", "<", "</", "a<?xml?>b<!-- ok -->c", "a<a HreF = ' HTTP://a b '/>t", "<a href href=https://abc>hi", "<a href=mailto:>a</a>", "<a href=HTTP://>a", "<a href='\u{7f}https://\tq\n\u{1f} '>", "<b>\0&#0;&#1114111;&#x110000;&#xD800;&#xDFFF;&#xD7FF;&#57344;&#X1F951; &amp;&gt;&lt;&quot;&apos;&#99999999999999;&#X;&#;</b>", "<p>a<br><hr>b</p><p>c</p>", "<title>xxx</titler>a</TITLE />b", "<noscript></noscript", "<a href='oops", "<a href=", "<b>_</b> <p>x\n</p><div>y", "<b>Fish &amp; chips</b>","<p onclick=\"x()\">Safe<script>evil()</script></p>","<b onclick=x>b</b>","<b>old</b>", "<img src=x onerror=alert(1)>","<p onclick=\"x()\">p</p>","<a href=\"java&#x73;cript:x\">x</a>","<a href='javascript:alert(1)'>x</a>"]{html(s)}
    html(&("<b>".repeat(MAX_DEPTH+10)+"x"));
    for tag in ALLOWED_TAGS.iter().chain(DROP_BODY_TAGS){
        html(&format!("before<{}>body</{tag}>after",tag.to_uppercase()));
    }
    let mut seed=731u32;
    let parts=["<",">","/","'","=","\r","\u{c}","&#","a","x","<h1>","<a href=", "<b>","</b>","</a>","&amp;","😀"];
    for _ in 0..24{
        let mut s=String::new();
        for _ in 0..12{
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            s.push_str(parts[(seed as usize)%parts.len()]);
        }
        html(&s);
    }
    for bad in [&[255,254][..],&[0xc0,0x80],&[0xed,0xa0,0x80],&[240,144,128]]{
        println!("{}",json!(["invalid",bad,ffi::sanitize_html_bytes(bad).unwrap_err() as i32]));
    }
}
