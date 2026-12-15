fn typed(raw: &str, kind: u32, file: &File) -> u32 {
    use RouteParamKindAst::*;
    let tag = [Text,SafeUint,SafeInt,Bool,Enum("Choice".into())];
    match validate_typed_param(raw,&tag[kind as usize],file) {
        Ok(()) => 0,
        Err(s) if s.starts_with("expected non-negative") => 7,
        Err(s) if s.starts_with("`uint`") => 8,
        Err(s) if s.starts_with("exceeds JavaScript safe integer maximum") => 9,
        Err(s) if s.starts_with("expected canonical") => 10,
        Err(s) if s.starts_with("exceeds JavaScript safe integer range") => 11,
        Err(s) if s.starts_with("expected `true`") => 12,
        Err(s) if s.starts_with("not a variant") => 13,
        Err(s) => panic!("{s}"),
    }
}

fn page_vectors() {
    let mut file=contract_syntax::parse("component App:\n  view:\n    text(\"ok\")").unwrap();
    let span=file.components[0].span;
    file.enums.push(contract_syntax::EnumDecl {
        name:"Choice".into(), span,
        variants:["Red","blue"].iter().map(|name|contract_syntax::VariantDecl{
            name:name.to_string(), fields:vec![], span
        }).collect()
    });
    let cases=["","-","0","00","02x","0a","01","-0","-00","-1","1","+1","1 ","9","10","abc","true","True","false","false!","Red","blue","RED",
        "9007199254740991","9007199254740992","-9007199254740991","-9007199254740992",
        "9223372036854775807","9223372036854775808","-9223372036854775808","-9223372036854775809",
        "18446744073709551615","18446744073709551616","1234567890123456789012345","/","é"];
    for kind in 0..5 {
        for s in cases {
            println!("typed\t{kind}\t{}\t{}",hex(s.as_bytes()),typed(s,kind,&file));
        }
    }
    for (total,n) in [(0,0),(0,4096),(1,4097),(12288,4096),(12289,4096),(16384,0),(16384,1),(16385,0)] {
        let (code,next) = if n>MAX_STATIC_PAGES_PER_ROUTE {(1u64,total)}
            else if total+n>MAX_STATIC_PAGES_TOTAL {(2,MAX_STATIC_PAGES_TOTAL+1)}
            else {(0,total+n)};
        println!("credit\t{total}\t{n}\t{}",(code<<32)|next as u64);
    }
    let mut keys=std::collections::BTreeMap::new();
    for &(mode,owner,pattern,raw) in CLAIMS {
        let url = if mode==2 {
            exact_route::canonical(&substitute_single_param(pattern,&exact_route::encode_route_segment(raw).unwrap()))
        } else { exact_route::canonical(pattern) };
        let key=folded(&url);
        let mut other=0;
        let mut status=0;
        if mode==2 {
            if let Some(&(tag,id))=keys.get(&key) {
                status=match tag {0=>14,1=>15,_ if id==owner=>16,_=>17};
                other=id;
            } else {keys.insert(key.clone(),(mode,owner));}
        } else if mode!=3 && !pattern.split('/').any(|s| s.starts_with(':')) {
            if mode==0 {keys.insert(key.clone(),(mode,owner));}
            else {keys.entry(key.clone()).or_insert((mode,owner));}
        }
        println!("path\t{mode}\t{owner}\t{}\t{}\t{}\t{}\t{other}\t{status}",hex(pattern.as_bytes()),hex(raw.as_bytes()),hex(url.as_bytes()),hex(key.as_bytes()));
    }
}

const CLAIMS: &[(u32,u32,&str,&str)] = &[
    (0,0,"/articles/featured",""),
    (0,1,"/articles/:slug",""),
    (0,2,"/articles/FEATURED",""),
    (3,3,"/articles/intro",""),
    (1,4,"/articles/:id",""),
    (1,5,"/articles/old",""),
    (1,6,"/articles/featured",""),
    (2,1,"/articles/:slug","intro"),
    (2,1,"/articles/:slug","Guide"),
    (2,1,"/articles/:slug","guide"),
    (2,1,"/articles/:slug","featured"),
    (2,1,"/articles/:slug","OLD"),
    (2,7,"/a/:slug","x"),
    (2,8,"/:section/x","b"),
    (2,8,"/:section/x","A"),
    (2,9,"/:p/:q","ß 🎉"),
    (2,10,"/./:x: uint/../:x","%2f"),
    (2,11,"/a//:slug/","1"),
    (2,12,"/a/:slug?query","2"),
    (2,13,"/a/:slug","_%."),
];
