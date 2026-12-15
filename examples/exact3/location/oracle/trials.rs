use super::*;
use loc::*;

mod cases {
    use exact_location::*;
    include!(concat!(env!("S"), "/cases.rs"));
}

fn escape(s:&str)->String {
    loc::encode_uri_component(s).replace('!',"%21").replace('*',"%2A").replace('(',"%28").replace(')',"%29").replace('\'',"%27")
}

fn list(parts: impl Iterator<Item=String>) -> String {
    parts.collect::<Vec<_>>().join(",")
}

pub fn config(table:&Routes)->String {
    table.rows().iter().map(|r|{
        let defs=list(r.params.iter().map(|d|{
            let (tag,variants)=match d.kind{
                Kind::Text=>(0,String::new()), Kind::Uint=>(1,String::new()),
                Kind::Bool=>(2,String::new()), Kind::SafeUint=>(3,String::new()),
                Kind::SafeInt=>(4,String::new()), Kind::Enum(v)=>(5,v.iter().map(|x|escape(x)).collect::<Vec<_>>().join("+")),
            };
            format!("{}:{tag}:{}:{variants}",escape(d.name),d.required as u8)
        }));
        let places=list(r.places.iter().map(|p|match p{ Place::Main=>"M",Place::Context=>"C",Place::Outlet(n)=>n }.into()));
        format!("{}|{}|{defs}|{places}|{}|{}|{}|{}|{}",r.name,r.pattern,r.contexts.join(","),r.default_context.unwrap_or(""),r.outlets.join(","),r.parent.unwrap_or(""),r.presentation as u32)
    }).collect::<Vec<_>>().join("\n")
}

pub fn check() {
    let mut a=vec![0u32;2_000_000];
    let mut count=0;
    let mut compare=|table:&Routes,url:&str|{
        let cfg=config(table);
        let want=answer(table.open(url).and_then(|v|table.url(&v)));
        assert_eq!(run(&mut a,13,url.as_bytes(),"",cfg.as_bytes()),want,"{url} {cfg}");
        count+=1;
    };
    for case in cases::cases() {
        for (_,value) in case.states {
            let url=case.table.url(&value).unwrap();
            compare(&case.table,&url);
        }
    }
    let all=cases::exhaustive();
    assert_eq!(all.len(),1848);
    for (table,value) in all {
        compare(&table,&table.url(&value).unwrap());
    }
    let t=cases::product();
    for s in ["/products/-1","/products/18446744073709551616","/products/42?variant=1&variant=2","/products/42?variant=1&%76ariant=2","/products/42?product=42","/products/42?unknown=1","/products/42?variant","/products/42#section","/products/%","/products/%+1","/products/%FF","/products/42?_context=%2Fsearch","/products/42?_context=%2Fproducts%2F1","/products/42?_outlet.secondary=%2Fproducts%2F1","/products/42?_other=1","https://example.test/products/42","//products/42","/missing"]{
        compare(&t,s);
    }
    let mut seed=0x8a179c421b37ee91u64;
    for _ in 0..1024 {
        seed^=seed<<13;seed^=seed>>7;seed^=seed<<17;
        compare(&t,&format!("/products/00{seed}?variant={}",seed.rotate_left(8)));
    }
    println!("{count} query comparisons matched");
}

fn binary(a:&mut [u32],op:u32,input:&[u8],cfg:&str)->Result<Vec<u8>,(u32,String,String)> {
    let p=k::loc_run(a,op,input,b"",cfg.as_bytes()).unwrap() as usize;
    assert_eq!(a[1],0);
    if a[2]!=0{return Err((a[2],read(a,a[3]),read(a,a[4])))}
    assert_ne!(p,0);
    Ok(a[p+1..][..a[p] as usize].iter().map(|&c|u8::try_from(c).unwrap()).collect())
}

fn trace(table:&Routes,mut projection:Projection)->Vec<u8>{
    let mut bytes=Vec::new();
    bytes.extend((projection.modals.len() as u64).to_le_bytes());
    bytes.extend((projection.columns.len() as u64).to_le_bytes());
    while let Some(pane)=projection.modals.last().or_else(||projection.columns.last()) {
        bytes.extend((pane.address.len() as u64).to_le_bytes());
        for part in pane.address.iter().rev() {
            bytes.extend((part.len() as u64).to_le_bytes());
            bytes.extend(part.as_bytes());
        }
        let n=pane.stack.len();
        bytes.extend((n as u64).to_le_bytes());
        for _ in 0..n {
            let d=projection.active().unwrap().clone();
            assert_eq!(projection.pop(),Some(d.clone()));
            let mut raw=Vec::new();
            fn text(out:&mut Vec<u8>,s:&str){
                out.extend((s.len() as u64).to_le_bytes());
                out.extend(s.as_bytes());
            }
            text(&mut raw,d.route());
            raw.extend((d.params().len() as u64).to_le_bytes());
            for (k,v) in d.params(){
                text(&mut raw,k);
                match v{
                    Parameter::Text(s)=>{raw.push(0);text(&mut raw,s)},
                    Parameter::Uint(n)=>{raw.push(1);raw.extend(n.to_le_bytes())},
                    Parameter::Bool(b)=>raw.extend([2,*b as u8]),
                    Parameter::SafeUint(n)=>{raw.push(3);raw.extend(n.to_le_bytes())},
                    Parameter::SafeInt(n)=>{raw.push(4);raw.extend(n.to_le_bytes())},
                    Parameter::Enum(s)=>{raw.push(5);text(&mut raw,s)},
                }
            }
            assert!(table.row(d.route()).is_ok());
            bytes.extend(raw);
        }
    }
    bytes
}

fn integrated(a:&mut [u32],table:&Routes,v:&Location){
    let cfg=config(table);
    let url=table.url_with_fragment(v).unwrap();
    let bytes=v.serialize(table).unwrap();
    assert_eq!(binary(a,15,url.as_bytes(),&cfg).unwrap(),bytes,"serialize {url}");
    assert_eq!(run(a,16,&bytes,"",cfg.as_bytes()),Ok(Some(url.clone())),"restore {url}");
    assert_eq!(binary(a,17,&bytes,&cfg).unwrap(),bytes,"restore bytes {url}");
    for (i,width) in [Width::Phone,Width::Wide].into_iter().enumerate() {
        for (j,p) in [table.project(v,width),table.cold_back(v,width)].into_iter().enumerate() {
            let expected=trace(table,p.unwrap());
            let actual=binary(a,19+i as u32+2*j as u32,url.as_bytes(),&cfg).unwrap();
            assert_eq!(actual,expected,"projection {url} {width:?} {j}");
        }
    }
}

pub fn trees(){
    let mut a=vec![0;8_000_000];
    let mut count=0;
    for case in cases::cases(){
        for (_,v) in case.states{
            integrated(&mut a,&case.table,&v);
            count+=1;
        }
    }
    for (table,v) in cases::exhaustive(){
        integrated(&mut a,&table,&v);
        count+=1;
    }
    let table=cases::design();
    let cfg=config(&table);
    let mut changes=0;
    for url in ["/documents/a","/documents/a?_outlet.secondary=%2Fdocuments%2Fb#hi","/documents/a?preview=true&selection=18446744073709551615#x"]{
        let v=table.open_with_fragment(url).unwrap();
        integrated(&mut a,&table,&v);
        count+=1;
        let b=v.serialize(&table).unwrap();
        let mut check=|x:&[u8]|{
            let want=answer(table.restore(x).and_then(|v|table.url_with_fragment(&v)));
            assert_eq!(run(&mut a,16,x,"",cfg.as_bytes()),want,"corrupt {x:?}");
            changes+=1;
        };
        for i in 0..b.len(){
            check(&b[..i]);
            let mut x=b.clone();
            x[i]^=255;
            check(&x);
        }
        let mut x=b.clone();
        x[3]=2;
        check(&x);
        x=b.clone();
        x.push(0);
        check(&x);
        if url=="/documents/a" {
            let i=b.iter().rposition(|&c|c==b'a').unwrap();
            let mut x=b.clone();
            x[i]=b'b';
            check(&x);
        }
    }
    println!("{count} ELV and projection fixtures (7 comparisons each), {changes} restore mutations matched");
}
