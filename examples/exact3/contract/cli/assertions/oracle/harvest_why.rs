use contract_syntax::{Node,Stmt};
use std::collections::{BTreeMap,BTreeSet};
include!("edges.rs");

fn why_vectors() {
    for s in [include_str!("preview.contract"),r#"component App:
  state n = 1
  derive z = twice + 1
  derive twice = n + n
  derive both = z + twice
  resource results = load(both) as shape number when n > 0
  derive x = y + n
  derive y = x
  provide:
    copy = results
  view:
    column:
      text(z)
      text(twice)
"#] {
        let f=contract_syntax::parse(s).unwrap();
        let c=f.components.iter().find(|c| c.name=="Root" || c.name=="App").unwrap();
        let injectors=BTreeMap::from([("copy".into(),vec!["Child".into(),"Á".into(),"Child".into()])]);
        for target in ["n","count","twice","x","y","results","copy","doubled","unknown"] {
            let edges=reader_edges(c,target,&injectors);
            let mut answer=Vec::new();
            for name in component_blast_radius(c,target,&injectors) {
                answer.extend_from_slice(name.as_bytes());
                answer.push(0);
            }
            println!("blast\t{}\t{}\t{}\t{}",hex(c.name.as_bytes()),hex(target.as_bytes()),hex(&edges),hex(&answer));
        }
    }
}

include!("refs_input.rs");

fn expected_refs(expr:&Expr)->Vec<u8> {
    let mut keys=Vec::new();
    for key in collect_ident_refs(expr) {
        keys.extend_from_slice(&u32::try_from(key.len()).unwrap().to_le_bytes());
        keys.extend_from_slice(key.as_bytes());
    }
    keys
}

fn name_vectors() {
    let f=contract_syntax::parse(include_str!("preview.contract")).unwrap();
    let span=f.components[0].span;
    // Use a real endpoint and rename only its alias in the parsed file.
    // The Rust query supplies group and qualified endpoint answers.
    let mut api=contract_syntax::parse(r#"api itemApi:
  url "https://items.example"
  source fetch() -> string:
    get "/item"
component App:
  resource r = itemApi.fetch()
  view:
    text(r.ok ?? "loading")"#).unwrap();
    let aliases=&mut api.names.vnext_mut().api_aliases;
    let lowered=aliases.remove(&("itemApi".into(),"fetch".into())).unwrap();
    aliases.insert(("api".into(),"ep".into()),lowered);
    for (mode,owner,name) in [(0,"","double"),(1,"Root","doubled"),(2,"api","ep")] {
        for q in ["","double","Double","Root","doubled","Root.doubled","root.doubled",
                  "Root/doubled","Root.doubler","Root.doubled.","api","ep","api.ep","ep.api",
                  ".double","Rootxdoubled","api-ep","Root-doubled","apixep","api/ep"] {
            let yes=if mode==2 {
                    let why=contract::why_json(&api,q);
                    why["matches"].as_array().unwrap().iter().any(|r|r["api"]==owner && r["endpoint"]==name)
                }
                else {
                    let why=contract::why_json(&f,q);
                    why["matches"].as_array().unwrap().iter().any(|r|r["name"]==name)
                };
            println!("select\t{mode}\t{}\t{}\t{}\t{}",hex(owner.as_bytes()),hex(name.as_bytes()),hex(q.as_bytes()),yes as u32);
        }
    }
    let emit=|expr:&Expr|println!("refs\t{}\t{}\t{}",hex(&reference_events(expr)),hex(&expected_refs(expr)),expected_refs(expr).len());
    for c in &f.components {
        for d in &c.derives {emit(&d.expr);}
    }
    emit(&Expr::Number(3.,span));
    emit(&Expr::Ident("".into(),span));
    for tags in [vec!["z","y","x","q","b","a"],vec!["a","b","a","b","b","a"],
                 vec!["z","a","b","c","d","y","x"],vec!["é","e\u{301}","λ","a\0b","a","aa",""]] {
        let args=tags.iter().map(|n|Expr::Ident(n.to_string(),span)).collect();
        emit(&Expr::Call("b".into(),args,span));
    }
}

// Same ordered multimap as collect_why_matches. The projected row ID
// keeps duplicate component names distinct.
fn links(rows:&[&str], key:&str)->(String,Vec<u32>,Vec<u32>,u64) {
    let mut names=String::new();
    let mut ends=Vec::new();
    let mut map:BTreeMap<&str,Vec<u32>>=BTreeMap::new();
    for (i,s) in rows.iter().enumerate() {
        names.push_str(s);
        ends.push(names.len() as u32);
        map.entry(s).or_default().push(i as u32);
    }
    let ids=map.values().flatten().copied().collect();
    let first=map.iter().filter(|(k,_)|**k<key).map(|(_,ids)|ids.len()).sum::<usize>();
    let count=map.get(key).map_or(0,Vec::len);
    (names,ends,ids,((first as u64)<<32)|(first+count) as u64)
}

fn link_vectors(){
    let bytes=|xs:&[u32]| hex(&xs.iter().flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>());
    for rows in [vec![],vec!["x"],vec!["b","a"],vec!["x","x","x","x"],
        vec!["x","b","a","b","b","a","d","f","g"],
        vec!["","λ","é","e\u{301}","a\0b","a","","abc","b","é"]] {
        for key in ["","a","a\0b","b","c","x","y","λ","é","💡"] {
            let (names,ends,ids,span)=links(&rows,key);
            println!("links\t{}\t{}\t{}\t{}\t{span}",hex(names.as_bytes()),bytes(&ends),hex(key.as_bytes()),bytes(&ids));
        }
    }
}
