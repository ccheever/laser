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
    for (total,n) in [(0,0),(0,4096),(1,4097),(12288,4096),(12289,4096),(16384,0),(16384,1),(16385,0),
                      (u32::MAX as usize-1,1),(u32::MAX as usize,1),(u32::MAX as usize,4097)] {
        let (code,next) = if n>MAX_STATIC_PAGES_PER_ROUTE {(1u64,total)}
            else if total+n>MAX_STATIC_PAGES_TOTAL {(2,MAX_STATIC_PAGES_TOTAL+1)}
            else {(0,total+n)};
        println!("credit\t{total}\t{n}\t{}",(code<<32)|next as u64);
    }
    // Same FNV bucket, same byte length, differing only at the last byte.
    // Ask the full compiler as well as recording the individual claims.
    let pair=include_str!("duplicate.contract").replace("/articles/", "/p/")
        .replace(r#""Guide", "guide""#,r#""ek", "e0""#);
    assert!(pair.contains(r#""/p/:slug""#) && pair.contains(r#""ek", "e0""#));
    contract::compile(&pair).expect("distinct page keys");
    for repeat in ["EK","E0"] {
        let duplicate=pair.replace(r#""e0"]"#,&format!(r#""e0", "{repeat}"]"#));
        assert_eq!(contract::compile(&duplicate).unwrap_err().id,"route-pages-duplicate");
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
    (2,7,"/p/:slug","ek"),
    (2,7,"/p/:slug","e0"),
    (2,7,"/p/:slug","EK"),
    (2,7,"/p/:slug","E0"),
    (2,8,"/p/:slug","ek"),
    (2,8,"/p/:slug","e0"),
];

fn page_error_vectors() {
    use RouteParamKindAst::*;
    let mut file=contract_syntax::parse("component App:\n  view:\n    text(\"ok\")").unwrap();
    let span=file.components[0].span;
    file.enums.push(contract_syntax::EnumDecl {
        name:"Choice".into(), span,
        variants:["Red","blue"].iter().map(|name|contract_syntax::VariantDecl{
            name:name.to_string(), fields:vec![], span
        }).collect()
    });
    let emit=|code:u32, idx:usize, name:&str, raw:&str, url:&str, owner:&str, msg:&str| {
        println!("pageerr\t{code}\t{idx}\t{}\t{}\t{}\t{}\t{}",hex(name.as_bytes()),hex(raw.as_bytes()),hex(url.as_bytes()),hex(owner.as_bytes()),hex(msg.as_bytes()));
    };
    let name="article";
    for (idx,raw) in ["","a/b","..","a?b",".","%2E%2e","\u{7f}","\t\n","\"\\🙂","\0"].into_iter().enumerate() {
        let msg=validate_segment(raw).unwrap_err();
        let body=format!(include_str!("element.fmt"), name,idx=idx,raw=raw,msg=msg);
        emit(segment(raw.as_bytes()),idx,name,raw,"","",&body);
    }
    for (kind,raw) in [(1,"01"),(1,"-2"),(1,"9007199254740992"),(2,"-0"),(2,"-9007199254740992"),(3,"True"),(4,"red")] {
        let tags=[Text,SafeUint,SafeInt,Bool,Enum("Choice".into())];
        let msg=validate_typed_param(raw,&tags[kind as usize],&file).unwrap_err();
        let idx=4095;
        let body=format!(include_str!("element.fmt"), name,idx=idx,raw=raw,msg=msg);
        emit(typed(raw,kind,&file),idx,name,raw,"","",&body);
    }
    for (source,code,route,raw,url,owner) in [
        (include_str!("duplicate.contract"),16,"article","guide","/articles/guide","article"),
        (include_str!("literal.contract"),14,"article","featured","/articles/featured","featured"),
        (include_str!("badtype.contract"),7,"item","abc","",""),
    ] {
        let err=contract::compile(source).unwrap_err();
        emit(code,1,route,raw,url,owner,&err.message);
    }
    let crossing=include_str!("crossing.contract");
    for raw in ["a","A"] {
        let source=crossing.replace(r#"["b"]"#,&format!(r#"["{raw}"]"#));
        let err=contract::compile(&source).unwrap_err();
        emit(17,0,"second",raw,&format!("/{raw}/x"),"first",&err.message);
    }
    let canon_url="/articles/old";
    emit(15,0,name,"old",canon_url,"",&format!(include_str!("redirect.fmt"),name,canon_url=canon_url));
    let idx=17;
    let raw="invalid";
    emit(19,idx,name,raw,"","",&format!(include_str!("encode.fmt"),name,idx=idx,raw=raw));
}

fn pass_vectors() {
    let name="story";
    let idx=17usize;
    let err="BadOpcode";
    let trap=format_args!("BadOpcode");
    let msgs=[
        ("route-pages-eval",format!(include_str!("page20.fmt"),name,err=err)),
        ("route-pages-eval",format!(include_str!("page21.fmt"),name,trap=trap)),
        ("type-route-pages",format!(include_str!("page22.fmt"),name)),
        ("route-pages-limit",format!(include_str!("page23.fmt"),name,4097,MAX_STATIC_PAGES_PER_ROUTE=MAX_STATIC_PAGES_PER_ROUTE)),
        ("route-pages-limit",format!(include_str!("page24.fmt"),name,MAX_STATIC_PAGES_TOTAL=MAX_STATIC_PAGES_TOTAL)),
        ("type-route-pages",format!(include_str!("page25.fmt"),name,idx=idx))
    ];
    for (i,(id,msg)) in msgs.into_iter().enumerate() {
        let expected=format!("routes\0{id}\0{msg}");
        println!("pagepass\t{}\t{idx}\t{}\t\t\t\t{}",20+i,hex(name.as_bytes()),hex(expected.as_bytes()));
    }
}

// Projection of the pure_rows filter in contract/lower/src/asserts.rs.
// Keep each attribute's original ordinal, including ignored attributes.
fn selection_vectors() {
    for rows in [
        vec![],vec![(0,"pages",false)],vec![(0,"pages",true)],
        vec![(0,"other",false),(1,"pages",true),(1,"pages",false),(2,"pages",false)],
        vec![(0,"pages",false),(0,"pages",true),(1,"Pages",false),(2,"pages",false),(3,"pages",false)],
        vec![(0,"",false),(1,"π",false),(1,"pages",false),(2,"pAges",false)],
    ] {
        let mut names=String::new();
        let mut fields=Vec::<u32>::new();
        let mut answer=Vec::new();
        let mut seen=BTreeSet::new();
        for (i,(row,name,external)) in rows.into_iter().enumerate() {
            fields.extend([row,names.len() as u32,name.len() as u32,u32::from(external)]);
            names.push_str(name);
            if name=="pages" && seen.insert(row) && !external {answer.push(i as u32);}
        }
        let bytes=|xs:&[u32]|hex(&xs.iter().flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>());
        println!("selection\t{}\t{}\t{}\t{}",hex(names.as_bytes()),bytes(&fields),bytes(&answer),answer.len());
    }
}

fn lease_vectors(){
    let mut cases=values();
    cases.push(Value::list(vec![Value::str(""),Value::str("é"),Value::Unit,Value::str("a\0b"),
                                Value::some(Value::str("n")),Value::str("π")]));
    for v in cases {
        let wire=prefix(&v);
        let mut spans=Vec::new();
        let count=if let Value::List(items)=v {
            let mut at=5u64;
            for x in items.iter() {
                let range=x.as_str().map_or(0,|s| ((at+5)<<32)|s.len() as u64);
                spans.extend_from_slice(&range.to_le_bytes());
                at+=prefix(x).len() as u64;
            }
            items.len() as i64
        } else {-2};
        println!("lease\t{}\t{}\t{count}",hex(&wire),hex(&spans));
    }
}
