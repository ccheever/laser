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
