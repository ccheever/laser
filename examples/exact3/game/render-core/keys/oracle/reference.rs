use exact_game_render_core::*;
use exact_gpu_device::ShaderKey;
use exact_game_core::Data;
use std::panic::catch_unwind;

fn row(name:&str,words:&[u32],blobs:&[&[u8]]){
    let mut data=Vec::<u8>::new();
    for word in words {data.extend(word.to_le_bytes())}
    for blob in blobs{
        data.extend((u32::try_from(blob.len()).unwrap()).to_le_bytes());
        data.extend(*blob)
    }
    data.resize(data.len().next_multiple_of(4),0);
    print!("{name} {}",data.len()+4);
    for word in data.chunks_exact(4){print!(" {}",u32::from_le_bytes(word.try_into().unwrap()))}
    println!()
}

#[derive(Clone,Copy,Data)]
struct Params{ x:f32, y:f32 }

const FIELDS:&[SnippetField]=&[
    SnippetField{name:"x",blend:FieldBlend::Blend},
    SnippetField{name:"y",blend:FieldBlend::Step},
];

fn main(){
    lexical();
    builders();
    preparations();
    std::panic::set_hook(Box::new(|_|{}));
    layouts();
    let plain=Shader::assemble("main","");
    std::fs::write("prelude",&plain.text).unwrap();
    for text in ["","a","\n\nλ","@vertex fn test() {}","a\0b","fn effect(){}","\u{85}"]{
        for timed in [false,true]{
            let assembled=if timed{Shader::assemble_with_time("main",text)}else{Shader::assemble("main",text)};
            let lines=assembled.text.strip_suffix(text).unwrap().matches('\n').count();
            row("shader",&[timed as u32,u32::try_from(lines).unwrap()],&[text.as_bytes(),assembled.text.as_bytes()]);
        }
    }
    for n in [0,1,124,125,126,127,10000]{row("lineno",&[u32::try_from(n).unwrap(),u32::try_from(plain.line(n)).unwrap()],&[])}
    let mut seed=12345u32;
    for n in [0,1,2,23,24,25,30,31,32,33,55,56,63,64,65,128,201,333]{
        let text:String=(0..n).map(|_|{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);(32+(seed>>26) as u8) as char}).collect();
        let key=text_key(&text);
        let digest=text_digest(&text);
        row("hash",&[digest as u32,(digest>>32) as u32],&[text.as_bytes(),&key.0]);
    }
    let selection=|name:&str,words:&[u32]|Selection{name:name.into(),words:words.into()};
    let mut keys=ShaderKeys::default();
    let check=|v:&[u8]|{
        let end=ShaderKeys::decode(v).map_or(0,|(_,rest)|v.len()-rest.len());
        row("bundle",&[u32::try_from(end).unwrap()],&[v])
    };
    check(&keys.encode());
    for (name,words) in [("",&[][..]),("meshes",&[]),("meshes",&[0]),("meshes",&[1]),("meshes",&[256]),("meshes",&[256,1]),("λ",&[u32::MAX,0])] {
        let r=Row::new(text_key(name),name);
        let sel=selection(name,words);
        keys.0.insert(sel.clone(),r);
        let mut one=ShaderKeys::default();
        one.0.insert(sel,r);
        let wire=one.encode();
        let packed:Vec<_>=words.iter().flat_map(|x|x.to_le_bytes()).collect();
        row("encode",&[r.text as u32,(r.text>>32) as u32],&[name.as_bytes(),&packed,&r.key.0,&wire]);
        check(&keys.encode());
    }
    for (name,words) in [("",&[][..]),("a",&[]),("meshes",&[]),("meshes",&[0]),("meshes",&[1]),("meshes",&[255]),("meshes",&[256]),("meshes",&[256,0]),("meshes",&[256,1]),("meshes",&[256,1,0]),("λ",&[u32::MAX,0]),("ω",&[])]{
        let sel=selection(name,words);
        let mut query=ShaderKeys::default();
        query.0.insert(sel.clone(),Row::new(ShaderKey([0;32]),""));
        let found=keys.key(&sel,name).ok();
        row("lookup",&[found.is_some() as u32],&[&keys.encode(),&query.encode(),&found.unwrap_or(ShaderKey([0;32])).0]);
    }
    let mut v=keys.encode();
    v.extend(b"manifest");
    check(&v);
    for i in [0,1,4,7,8,9,11,12,13,19,20,22,23,39,40,51,52,59,60,61,v.len()-9,v.len()-8] {check(&v[..i])}
    for i in [0,7,8,11,12,15,16,19,60,64,67,69,70,v.len()-60]{
        let mut changed=v.clone();
        changed[i]=255;
        check(&changed);
    }
    let single=|name:&str,words:&[u32]|{
        let mut k=ShaderKeys::default();
        k.0.insert(selection(name,words),Row::new(ShaderKey([22;32]),"w"));
        k.encode()
    };
    for (a,b) in [(single("a",&[]),single("a",&[])),(single("a",&[1]),single("a",&[1])),
        (single("b",&[]),single("a",&[])),(single("z",&[256]),single("z",&[1])),
        (single("z",&[2,1]),single("z",&[2])),(single("z",&[0]),single("z",&[]))] {
        let mut first=a; first[8]=2;first.extend(&b[12..]);check(&first)
    }
    let snippet=ShaderSnippet::new::<Params>("f","fn effect(){}",&FIELDS);
    let a=[[0.,-0.,1.,-5.25],[7.,8.,9.,-10.]];
    let b=[[12.,1.,0.,0.5],[11.,12.,13.,14.]];
    for t in [-1.,0.,0.25,0.5,f32::from_bits(0x3f7fffff),1.,2.]{
        let packed=snippet.pack::<3>(&a,&b);
        let mut words=vec![t.to_bits()];
        for lane in a.iter().chain(&b){words.extend(lane.map(f32::to_bits))}
        for v in snippet.blend::<3>(&packed,t){words.extend(v.value.map(f32::to_bits))}
        row("packed",&words,&[&packed])
    }
    for text in [
        "fn effect() {}","fn other(){}","",
        "fn effect(){ builtin(effect); }","effect(); fn effect(){}",
        "const x=1; struct S{const y=0; x:f32,} fn effect(){}",
        "fn effect() {} fn", "fn effect(){ var local=3; }", "fn effect(){} effect",
        "fn effect(){} alias x = a(effect:T);","fn effect(){} override x = a(effect:T);",
        "alias T = f32; var<private> a:T; override b:T; const g=1.; fn effect() -> T { return a+b+g; }",
        "struct S{effect:f32,} fn effect(p:S)->f32{return p.effect;}",
        "const p=1.; fn effect(p:f32){}","fn effect(){let effect = 1.;}",
        "const r=2; fn effect(){var<private> r:i32;}",
        "fn effect(){const effect = 1;}","var<unclosed effect",
        "const position=0; fn effect(@builtin(position) a:f32){a.position;}",
        "const flat=0; @interpolate(flat) fn effect(){}",
        "const error=3; @diagnostic(error,x) fn effect(){}",
        "fn effect(){// effect\n/* a /* b */ c */ effect();}/*",
        "const λ=1.23; //x\u{85}fn\u{2028}effect(){ λ; }",
        "fn\t\u{200f}effect(){}\u{200e}// line\r\n\u{2029}effect",
        "fn effect( ) { /*/ */ let a_Z09=2.5; }",
    ]{
        for unscoped in [false,true]{
            let module=ShaderSnippet::new::<Params>("t",text,FIELDS);
            let result=catch_unwind(||if unscoped{module.assemble_seeded("ns")}else{module.assemble("ns")});
            let status=match &result{Ok(_)=>0,Err(_) if text.contains("fn effect")=>2,Err(_)=>1};
            let shadow=if status==2 {
                let err=result.as_ref().unwrap_err();
                let msg=err.downcast_ref::<String>().expect("shadow diagnostic");
                msg.split("declares `").nth(1).unwrap().split('`').next().unwrap()
            }else{""};
            row("scope",&[unscoped as u32,status],&[text.as_bytes(),result.as_deref().unwrap_or_default().as_bytes(),shadow.as_bytes()]);
        }
    }
}

include!(concat!(env!("OUT_DIR"),"/tokens.rs"));
include!(concat!(env!("OUT_DIR"),"/diagnostics.rs"));
fn lexical(){
    for s in ["/* /*/ x */ y", "x /* /*/ */ */ w", "x /* /*/ */ w",
              "x /* /**/ */ w", "/*/*/ */ z", "a /*/**/*/ b", "/**/ q",
              "//","/*","//a\nq", "/* x */\nA", "/*/*", "/**/", "/* fn effect */ effect",
        "f.1.1 0.0 z.0 ZzAa_09 A0_Zz.A0𐀀a q\u{80}q αβz", "/* /* */ a */ b",
        "0.09 9.0 1.4_2","//a\u{85}word//x\u{2029}//",
        "._/ 09AZaz:@.\t\u{b}\u{c}0 //end", "0\r1\n2\u{200e}3\u{200f}4"] {
        let mut pos=0;
        for (a,b) in tokens(s) {
            row("token",&[pos,u32::try_from(a).unwrap(),u32::try_from(b).unwrap()],&[s.as_bytes()]);
            pos=u32::try_from(b).unwrap();
        }
        row("token",&[pos,0,0],&[s.as_bytes()]);
    }
    for c in (0u32..=130).chain([132,133,134,8205,8206,8207,8208,8231,8232,8233,8234]){
        let s=format!("w{}z",char::from_u32(c).unwrap());
        let (a,b)=tokens(&s).next().unwrap();
        row("token",&[0,u32::try_from(a).unwrap(),u32::try_from(b).unwrap()],&[s.as_bytes()]);
    }
}

fn builders() {
    let make = |rows:&[(&str,&[u32],u8,u64)]| {
        let mut keys=ShaderKeys::default();
        for &(name,words,k,text) in rows {
            keys.0.insert(Selection{name:name.into(),words:words.into()}, Row{key:ShaderKey([k;32]),text});
        }
        keys
    };
    let own=make(&[("own",&[1,1,1],1,10)]);
    let multi=make(&[("λ",&[],2,99),("a",&[0,10,256,u32::MAX],3,16),("own",&[1,1,1],1,10)]);
    let changed=make(&[("a",&[0,10,256,u32::MAX],3,17),("own",&[1,1,1],2,10),("own",&[1,256],4,11),("λ",&[],4,17),("",&[],0,0),("𐀀",&[1],0,0)]);
    let empty=ShaderKeys::default();
    for (first,second,third) in [(&empty,&empty,&empty),(&own,&own,&changed),(&own,&multi,&changed),
        (&multi,&changed,&own),(&changed,&own,&multi),(&empty,&multi,&own),(&multi,&empty,&changed)] {
        let mut state=TableBuilder::default();
        let mut errors=vec![];
        for (keys,from) in [(first,"producer 0 (own)"),(second,"β"),(third,"producer 1 (own)")] {
            if let Err(messages)=state.merge(keys,from) {
                for e in messages {
                    errors.extend((u32::try_from(e.len()).unwrap()).to_le_bytes());
                    errors.extend(e.as_bytes());
                }
            }
        }
        row("builder",&[],&[&first.encode(),&second.encode(),&third.encode(),&state.table().encode(),&errors]);
    }
}

fn layouts() {
    const WRONG: &[SnippetField]=&[FIELDS[1],FIELDS[0]];
    const SHORT: &[SnippetField]=&[FIELDS[0]];
    for fields in [FIELDS,WRONG,SHORT,&[]] {
        for record in [false,true] {
            for keyed in [false,true] {
                let got=catch_unwind(|| match (record,keyed) {
                    (true,true)=>ShaderSnippet::keyed::<Params>("p",u64::MAX,fields),
                    (false,true)=>ShaderSnippet::keyed::<u32>("p",u64::MAX,fields),
                    (true,false)=>ShaderSnippet::module::<Params>("p","λ",fields),
                    (false,false)=>ShaderSnippet::module::<u32>("p","λ",fields),
                });
                let (code,digest,n)=match got {
                    Ok(s)=>(0,s.digest(),u32::try_from(s.fields().len()).unwrap()),
                    Err(e)=>{
                        let message=e.downcast_ref::<String>().unwrap();
                        let code=if message.contains("must be a Data struct"){1}
                        else{assert!(message.contains("fields disagree"));2};
                        (code,0,0)
                    }
                };
                let names:Vec<_>=fields.iter().flat_map(|f|(u32::try_from(f.name.len()).unwrap()).to_le_bytes().into_iter().chain(f.name.bytes())).collect();
                let tags:Vec<_>=fields.iter().map(|f|f.blend as u8).collect();
                row("layout",&[record as u32,keyed as u32,code,digest as u32,(digest>>32) as u32,n],&[&names,&tags]);
            }
        }
    }
}

// The producer and selection words in tests/key_refusals.rs.
struct Own(&'static str, &'static [u32]);
impl Producer for Own {
    fn register(&mut self, r: &mut Registrar<'_>) {
        r.name("own");
        r.shader(format!(
            "@vertex fn v() -> @builtin(position) vec4f {{ return vec4f(0.0); }}\n\
             @fragment fn f() -> @location(0) vec4f {{ return vec4f(1.0); }} // {}",
            self.0
        ));
        r.shader_part(1, self.1);
        r.pipeline(Pipeline::new(Role::Color, "v", &[]).procedural().fragment("f"));
    }
    fn sync(&mut self, _: &Changes<'_>, _: &mut Records<'_>) {}
    fn draw(&self, _: Role, _: &mut Pass<'_>) {}
    fn report(&self, _: &ViewMath, _: &mut Reported<'_>) {}
}

fn preparations() {
    for i in 0..8 {
        let mut r=Renderer::new(Default::default(),1,1);
        r.record_selections().unwrap();
        if i!=0 {
            r.add(Own("first",&[1]));
            r.add(Own("second",&[2]));
        }
        let mut keys=r.shader_table(text_key).unwrap();
        if i==0 {
            for (name,words) in [("other-clear",vec![]),(PIXEL_CLEAR,vec![0])] {
                keys.0.insert(Selection{name:name.into(),words},Row::new(ShaderKey([45;32]),"other"));
            }
        }
        if i&1!=0 {
            keys.0.insert(Selection{name:PIXEL_CLEAR.into(),words:vec![]}, Row::new(ShaderKey([121;32]),"clear"));
        }
        if i&2!=0 { keys.0.retain(|s,_|s.name==PIXEL_CLEAR); }
        if i&4!=0 {
            for (s,entry) in &mut keys.0 {
                if s.name=="own" {entry.key=ShaderKey([9;32]);}
            }
        }
        let mut results=Vec::new();
        let selected=r.selections();
        for (s,shader) in selected.iter().zip(r.shaders()) {
            let selection=s.as_ref().unwrap();
            let result=keys.key(selection,&shader.text);
            let mut query=ShaderKeys::default();
            query.0.insert(selection.clone(),Row::new(ShaderKey([0;32]),""));
            match result {
                Ok(k)=>{results.extend(0u32.to_le_bytes()); results.extend(k.0);}
                Err(e)=>{
                    row("diagnostic",&[if i&2!=0{1}else{3}],&[&query.encode(),e.as_bytes()]);
                    results.extend((u32::try_from(e.len()).unwrap()).to_le_bytes());
                    results.extend(e.as_bytes());
                }
            }
        }
        let mut expected=Vec::new();
        let refused=match r.prepare_shader_keys(keys.clone()){
            Ok(p)=>{
                r.commit_shader_keys(p);
                for key in r.shader_keys(){expected.extend(key.unwrap().0)}
                false
            }
            Err(e)=>{expected.extend(e.as_bytes());true}
        };
        row("prepare",&[u32::try_from(selected.len()).unwrap(),refused as u32,i&1],&[&keys.encode(),&results,&expected]);
    }
    let mut keys=ShaderKeys::default();
    let s=Selection{name:"λ".into(),words:vec![1,u32::MAX]};
    keys.0.insert(s.clone(),Row::new(text_key("ok"),"stale"));
    row("diagnostic",&[2],&[&keys.encode(),keys.key(&s,"ok").unwrap_err().as_bytes()]);
    for name in ["", "λ", "x \0 / []", "renderer"] {
        let mut query=ShaderKeys::default();
        query.0.insert(Selection{name:name.into(),words:vec![]},Row::new(ShaderKey([0;32]),""));
        for (code,message) in [(5,undeclared(name)),(6,unrecorded(name))] {
            row("diagnostic",&[code],&[&query.encode(),message.as_bytes()]);
        }
    }
}
