fn escape(s:&str)->String {
    stock::encode_uri_component(s).replace('!',"%21").replace('*',"%2A").replace('(',"%28").replace(')',"%29").replace('\'',"%27")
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


fn browsers(v:&mut Vectors){
    let mut inputs:Vec<String>=["", ".", "..", "/a/..//b", "/a/%2e%2E///", "/doc?sort=a+b#?sort=c", "myapp:///posts/42", "file:///tmp/x", "HTTP://x/a?b=1#c", "myapp:foo", "%FF%E2%82x%00", " a\n\r\t ", "ä🧭", "https:/\\x?b#f"].into_iter().map(String::from).collect();
    let atoms=["%20","%2e","%","%C3","%AF","%FF","%00",".","..","/","?","#","=","&","\\"," ","\t","\0","\r","🧭","é","~","\u{7f}","sort","+","a","^","'","@","\u{1}","%EF%BF","%F0%9F"];
    let mut z=0x92bc4319u32;
    for i in 0..2048 {
        let mut s=String::from(["", "/", "myapp:", "http://", "/x?sort="][i%5]);
        for _ in 0..i%39 {
            z^=z<<13; z^=z>>17; z^=z<<5;
            s.push_str(atoms[z as usize%atoms.len()]);
        }
        inputs.push(s);
    }
    for s in &inputs {
        for (op,value) in [(0,stock::url::canonical(s)),(1,stock::fragment_of(s)),(2,stock::encode_fragment(s)),(3,stock::location_of(s)),(5,stock::encode_uri_component(s)),(8,stock::decode_url(s,false)),(9,stock::decode_url(s,true)),(10,stock::search_param_url(s,"sort"))]{
            v.optional(op,s,"sort","",Some(value));
        }
        v.optional(4,s,"myapp","/open?q=%s",stock::protocol_location_of(s,"myapp","/open?q=%s"));
        v.optional(7,s,"","",stock::fragment_id(s));
        match stock::encode_route_segment(s){
            Ok(x)=>v.optional(6,s,"","",Some(x)),
            Err(e)=>v.save(6,s.as_bytes(),"","",0,e.reason as u32+1,e.detail.as_bytes(),e.fix)
        }
    }
    for t in ["//%s","/%s/%s","/%s#","%s","/none","/%s/.."] {
        v.optional(4,"MYAPP:x","myapp",t,stock::protocol_location_of("MYAPP:x","myapp",t));
    }
    for (s,k) in [("/doc#tab?sort=recent","sort"),("/doc?sort=asc#tab?sort=recent","sort"),("/doc?sort=asc#tab?other=1","other"),("/doc?#tab?sort=recent","sort"),("/doc?#sort=recent","sort"),("/doc?a=1&b=hello+world#sec?c=3","b")] {
        v.optional(10,s,k,"",Some(stock::search_param_url(s,k)));
    }
    for s in ["myapp:/posts/42","myapp:///posts/42","myapp://posts/42","file:///tmp/x","myapp:/posts/42?a=1#h"] {
        v.optional(3,s,"","",Some(stock::location_of(s)));
    }
    for s in ["/?q=a&junk&%zz&=a&_context=%2F","/?q=1&q=2","/?q=%ff","/?z=1#frag","/?q","/?q=a+z"] {
        v.text(12,s,"q","",0,web_entry_query(s,|k|k=="q"));
    }
}

fn fixtures(v:&mut Vectors){
    let d=design();
    for url in ["/documents/a","/documents/a?_outlet.secondary=%2Fdocuments%2Fb#hi","/documents/a?preview=true&selection=18446744073709551615#x"]{
        let value=d.open_with_fragment(url).unwrap();
        v.round(&d,&value);
        let b=value.serialize(&d).unwrap();
        let mut record=|x:&[u8]|v.binary(16,x,&config(&d),d.restore(x).and_then(|y|d.url_with_fragment(&y)).map(String::into_bytes));
        for i in 0..b.len(){
            record(&b[..i]);
            let mut x=b.clone(); x[i]^=255; record(&x);
        }
        let mut x=b.clone(); x[3]=2; record(&x);
        x=b.clone(); x.push(0); record(&x);
        if url=="/documents/a" {
            let i=b.iter().rposition(|&c|c==b'a').unwrap();
            x=b.clone(); x[i]=b'b'; record(&x);
        }
    }
    let t=product();
    for s in ["/products/-1","/products/18446744073709551616","/products/42?variant=1&variant=2","/products/42?variant=1&%76ariant=2","/products/42?product=42","/products/42?unknown=1","/products/42?variant","/products/42#section","/products/%","/products/%+1","/products/%FF","/products/42?_context=%2Fsearch","/products/42?_context=%2Fproducts%2F1","/products/42?_outlet.secondary=%2Fproducts%2F1","/products/42?_other=1","https://example.test/products/42","//products/42","/missing"]{
        v.parse(13,&t,&Query,s);
    }
    let mut seed=0x8a179c421b37ee91u64;
    for _ in 0..1024 {
        seed^=seed<<13;seed^=seed>>7;seed^=seed<<17;
        v.parse(13,&t,&Query,&format!("/products/00{seed}?variant={}",seed.rotate_left(8)));
    }
    for s in ["/products/00042?variant=0003","/%70roducts/%34%32?%76ariant=3","/products/42?_context=%2fshop","/products/42?","/products/42?variant=3&_context=%2Fsearch%3Fq%3Da%2Bb"] {v.parse(13,&t,&Query,s);}
    for s in ["/documents/.","/documents/..","/documents/a%2Fb","/documents/a%5Cb","/documents/a?preview=1"] {v.parse(13,&d,&Query,s);}
    let t=Routes::new(notes_routes()).unwrap();
    for s in ["/notes/9007199254740991?offset=-9007199254740991","/notes/9007199254740992","/notes/1?offset=-9007199254740992","/notes/7#sec","/notes/7# section ","/notes/7#section 1","/notes/7#section%202","/notes/7#","/notes/8#section 1"] {
        v.parse(13,&t,&Query,s);
        let value=t.open_with_fragment(s);
        if let Ok(ref x)=value {v.round(&t,x);}
        v.text(14,s,"",&config(&t),0,value.and_then(|x|t.url_with_fragment(&x)));
    }
    for (path,map,status) in [("/n/:old",&[("id","old")][..],301),("/notes/:old",&[("id","old")],301),("/old-note",&[],301),("/n/:old",&[("id","old")],200),("/n/:old/:extra",&[("id","old"),("bogus","extra")],301)]{
        let rules=[Redirect{from_pattern:path,to_route:"note",param_map:map,status}];
        let cfg=format!("{}\n>|{path}|note|{}|{status}",config(&t),list(map.iter().map(|(k,s)|format!("{k}:{s}"))));
        for s in ["/n/42?offset=-3#section 1","/notes/42","/n/nope","/n/42?offset=1\r\nLocation: https://evil.example","/n/42?offset=1 2"]{
            let result=RedirectTable::new(&t,&rules).and_then(|r|r.resolve(s));
            let st=result.as_ref().ok().and_then(|r|r.status).unwrap_or_default();
            v.text(23,s,"",&cfg,st.into(),result.map(|r|r.url));
        }
    }
    roots(v);
}

fn roots(v:&mut Vectors){
    let root=Route{name:"root",pattern:"/",params:&[],places:&[Place::Main],contexts:&[],default_context:None,outlets:&[],parent:None,presentation:Presentation::Column};
    let detail=Route{name:"detail",pattern:"/notes/:id",params:&[Param{name:"id",kind:Kind::Text,required:true}],..root.clone()};
    let pair=[root.clone(),detail];
    let table=Routes::new(&pair).unwrap();
    for s in ["/","/?","/notes/1","/notes/%31","/notes/%c3%a9","/?q=1"] {v.parse(13,&table,&Query,s);}
    let duplicate=[root.clone(),Route{name:"other",..root.clone()}];
    for n in [1,2] {
        v.text(11,"","",if n==1{"root|/||M"}else{"root|/||M\nother|/||M"},0,Routes::new(&duplicate[..n]).map(|_|String::new()));
    }
    for name in ["q","MixedCase","snake_case","a b","é","\u{feff}key","\0","","_reserved"]{
        let params=[Param{name,kind:Kind::Text,required:false}];
        let rows=[Route{params:&params,..root.clone()}];
        let t=Routes::new(&rows);
        let cfg=format!("root|/|{}:0:0|M",escape(name));
        v.text(11,"","",&cfg,0,t.as_ref().map(|_|String::new()).map_err(Clone::clone));
        if let Ok(t)=t {
            if name=="q"{v.parse(13,&t,&Query,"/?q=%c3%a9+");}
            let values=if name=="q"{["","0","é","+","a b","/","?","&","'","%"].map(String::from).to_vec()}else{vec!["\0\u{1}\n\t\u{7f}\u{85}".into(),"x".repeat(257),"é".repeat(32768)]};
            for text in values{
                let d=t.destination("root",[(name.to_owned(),Parameter::Text(text))].into()).unwrap();
                let value=t.location(d,None,Default::default()).unwrap();
                v.round(&t,&value);
                v.parse(13,&t,&Query,&t.url(&value).unwrap());
            }
        }
    }
}

fn declaration(rows:&[Declared],params:&[&str],queries:&[&str])->String{
    let mut cfg=format!("!|{}|{}",params.join(","),queries.join(","));
    for r in rows{
        let parent=r.parent.map(|n|n.to_string()).unwrap_or_default();
        let flag=if r.notfound{"N"}else if r.tab{"T"}else{"D"};
        cfg.push_str(&format!("\n{}|{}||||||{parent}|||{flag}",r.name,r.pattern));
    }
    cfg
}
fn declarations(v:&mut Vectors){
    for seed in 1..20_000u64 {
        let mut d=Draw(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15)|1);
        let rows=rows(&mut d);
        let params:Vec<_>=(0..d.below(3)).map(|_|d.pick(&PARAMS)).collect();
        let queries:Vec<_>=(0..d.below(3)).map(|_|d.pick(&["q","a","id"])).collect();
        let url=if d.below(2)==0{d.pick(&URLS).to_string()}else{composed(&mut d)};
        let cfg=declaration(&rows,&params,&queries);
        for raw in [None,Some(url.as_str())] {
            let res=canonical(&rows,&params,&queries,raw);
            if let (Some(_),Ok(s))=(raw,&res){
                v.text(25,s,"",&cfg,0,canonical(&rows,&params,&queries,Some(s)));
            }
            v.text(if raw.is_some(){25}else{26},raw.unwrap_or(""),"",&cfg,0,res);
        }
    }
}

fn alternatives(v:&mut Vectors){
    let codecs:[(u32,&dyn Spelling);4]=[(13,&Query),(40,&nested::Nested),(41,&prefix::Prefix),(42,&grouped::Grouped)];
    let mut round=|t:&Routes,x:&Location|{
        v.round(t,x);
        for (op,c) in codecs{
            let url=c.encode(t,x).unwrap();
            v.parse(op,t,c,&url);
            v.text(op+50,&t.url(x).unwrap(),"",&config(t),0,Ok(url));
        }
    };
    for case in cases(){
        for (_,x) in case.states {round(&case.table,&x);}
    }
    let all=exhaustive();
    assert_eq!(all.len(),1848);
    for (t,x) in all{round(&t,&x);}
    let mut generator=Generator(0x8a17_9c42_1b37_ee91);
    for case in cases(){
        let t=&case.table;
        for _ in 0..1024 {
            let x=generator.value(&case);
            for (op,c) in codecs {
                let url=c.encode(t,&x).unwrap();
                v.parse(op,t,c,&url);
                let cut=generator.next() as usize%(url.len()+1);
                for altered in [url[..cut].to_owned(),format!("{}%",&url[..cut]),format!("{url}&unknown=1")]{
                    v.parse(op,t,c,&altered);
                }
            }
        }
    }
    for (op,c) in codecs{
        let table=design();
        for _ in 0..4096{
            let n=generator.next()%96;
            let s:String=(0..n).map(|_|char::from_u32((generator.next()%0x110000) as u32).unwrap_or('\0')).collect();
            v.parse(op,&table,c,&s);
        }
    }
    let table=product();
    for s in ["/search/products/42?q=desk%20lamp&variant=3","/shop/products/42","/search/products/42?q=a&q=b","/search/products/42","/search/products/42?q=a&other=b"]{
        v.parse(40,&table,&nested::Nested,s);
    }
}
