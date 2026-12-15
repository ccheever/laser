fn opt_text(d:&mut Vec<u8>,x:Option<&str>){
    u(d,x.is_some() as u32);if let Some(v)=x{string(d,v)}
}
pub(crate) fn side_row(out:&mut Vec<u8>,mode:u32,key:&str,shown:&str,l:Option<&str>,r:Option<&str>,other:Option<&str>,prefix:&str){
    use import::astryx as a;
    let name=|v:Vec<String>|import::forma_name(prefix,&v.iter().map(String::as_str).collect::<Vec<_>>());
    u(out,mode);string(out,key);string(out,shown);
    opt_text(out,l);opt_text(out,r);opt_text(out,other);
    let (k,token)=if mode==1{("local",a::local_name(key,prefix))}
        else{match a::kind(key){
            a::Kind::Reported(r)=>("reported",r),
            a::Kind::Colour(v)=>("colour",name(v)),
            a::Kind::Other(k,v)=>(k,name(v))
        }};
    string(out,k);string(out,&token);
}
fn packages(){
    for text in [r##"{}"##,"","1","[[","null",r##"{"light":true,"dark":{}}"##,r##"{"light":{},"dark":[]}"##,
        r##"{"light":{},"dark":{}}"##,r##"{"light":{"--color-bg":"#000","a":1},"dark":{"--color-bg":"#FFF","b":false},"local":{"a":7,"--color-bg":"red"}}"##,
        r##"{"dark":{"b":"v","a":"dd","c":"c"},"local":{"b":"x","a":"\u0000","e":"e"},"light":{"b":0,"a":"dd","z":"z"}}"##,
        r##"{"light":{"--color-text-red":"red","--color-b":"b"},"dark":{"--color-text-red":"blue","--color-b":"#def"},"local":{"--astryx-theme-ui-color-btn":"blue","b":null}}"##,
        r##"{"light":{},"dark":{},"local":{"a":null,"b":[3],"c":false}}"##]{
        package_row(text)
    }
    for text in [
        r##"{"light":{"--text-body-size":"16px","--text-body-weight":"700","--text-body-leading":"1.1","--text-m-weight":"2","--text-X":"3","--size-a":"var(--f)"},"dark":{"--text-body-size":" 16px","--text-body-weight":"700","--text-body-leading":"1.1","--size-a":"var(--f)"}}"##,
        r##"{"light":{"--color-surface.body":"red","--color-background-body":"red","--color-space.s2":"blue","--spacing-2":"0"},"dark":{"--color-surface.body":"red","--color-background-body":"red","--color-space.s2":"blue","--spacing-2":"0"},"local":{"--color-a":"#fff","a":"#123","b":"var(--x)","c":" rgb(0  0  0) "}}"##,
        r##"{"light":{"--text-body":"10px","--text-body-size":"16px","--text-body-weight":"var(--w)","--shadow-inset-3":"5px"},"dark":{"--text-body-size":"16px","--text-body-weight":"var(--w)","--shadow-inset-3":"5px"}}"##,
    ]{package_row(text)}
    let mut seed=813u32;
    for i in 0..84{
        let mut obj=serde_json::json!({"dark":{},"light":{},"local":{}});
        for side in ["dark","light","local"]{
            for key in ["--color-ink","--color-text-x","--spacing-3","--shadow","--text-h-size","--text-h-weight","--text-h-leading","--focus-outline-style","--astryx-theme-light-color-pane"]{
                seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let x=(seed>>8) as usize%10;
                if x==0{continue}
                obj[side][key]=if x==1{serde_json::Value::Null}else{serde_json::Value::String(["","","#abc","red","4px","600","1.5","","var(--x)"," 2rem "][x].into())}
            }
        }
        if i<3{obj[["light","dark","local"][i]]["long"]=serde_json::Value::String("z".repeat(4097))}
        if (3..6).contains(&i){obj[["light","dark","local"][i-3]]["deep"]=serde_json::Value::String("(".repeat(33))}
        package_row(&obj.to_string())
    }
}
fn package_row(text:&str){
    let mut raw=vec![];
    let result=import::astryx::package(text,"a",&mut raw);
    if let Err(ds)=result{raw.clear();u(&mut raw,1);raw.extend(diag(&ds[0]))}
    if raw[0]==0{proposals(text,&raw)}
    row(9,&json_answer(text,false),b"a",&raw)
}
