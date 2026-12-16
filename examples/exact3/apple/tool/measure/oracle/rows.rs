pub fn rounded(n:u64,step:u64)->u64 {round(n,step)}
pub fn rows() {
    let base="# Device rows\n\n[hello]\nbytes = 1\n\n[notes]\nbytes = 2\n\n[list]\nbytes = 3\n";
    let row="[notebook]\nbytes = 4";
    let revised=add_row(base,"notes","notebook",row).unwrap();
    for (s,after,app,next) in [
        ("a=1","a","a","[a]"),("x=[1]\n[a]","a","a","[a]"),("[a]","a","a","x=1\n[a]"),
        ("[a]\nx=true","a","a","[a]\nx = true"),("[a]\nx=true","a","a","[a]\nx=false"),
        ("[a]\nx=0.0","a","a","[a]\nx=-0.0"),("[a]\nx=1.0","a","a","[a]\nx=2.0"),
        ("[a]\nx=1.0","a","a","[a]\nx=1"),("[a]\nx=nan","a","a","[a]\nx = nan"),
        ("[a]\nx='ab'","a","a","[a]\nx=\"ab\""),("[a]\nx='ab'","a","a","[a]\nx='ac'"),
        ("[a]\nx=1999-01-01","a","a","[a]\nx=2000-01-01"),
        ("[a]\nx=1999-01-01","a","a","[a]\nx = 1999-01-01"),
        ("[a]\nx=[1,2]","a","a","[a]\nx=[2,1]"),
        ("[a]\nx=[1,2]","a","a","[a]\nx = [1, 2,]"),
        ("[a]\nx={a=1,b=[true]}\ny=2","a","a","[a]\ny=2\nx={b=[true],a=1}"),
        ("[a]\nx={a=1,b=[true]}\ny=2","a","a","[a]\ny=2\nx={b=[false],a=1}"),
        ("[a]\nx=1","a","a","[b]\nx=1"),
        (base,"notes","notebook",row),(base,"missing","notebook",row),(&revised,"notes","notebook",row),
        (&revised,"notes","notebook","[notebook]\nbytes = 5"),(base,"list","notebook",row),
        (base,"hello","list","[list]\nbytes=3"),(base,"hello","list","[list]\nother=3"),
        ("  [a]  \r\nx=1 \r\n\n[b]\ny=1","a","a","[a]\nx=4"),("bad","x","a","[a]"),
        ("[a]\nx=1","a","a","bad"),("[a]\nx=1","a","a","[a]\nx=1\ny=2"),
        ("[a]\nx=1\ny=2","a","a","[a]\ny=2\nx=1"),("[a]\nx=1","a","a","[a]\nx=4294967297")] {
        let result=add_row(s,after,app,next).map_err(String::from);
        let code=match &result {
            Err(e) if e.contains("ledger has no")=>3, Err(_)=>4,
            Ok(v) if v==s=>0, Ok(_) if s.contains(&format!("[{app}]"))=>1, Ok(_)=>2
        };
        println!("{}",json!(["row",s,after,app,next,code,result.unwrap_or_default()]));
    }
}

pub fn outputs() {
    let app="hello";
    for (exe,bundle,entries) in [
        (0,0,vec![]),
        (16384,32768,vec![("swift:a",8192),("swift:b",8192),("resource:plan",16384)]),
        (16385,32769,vec![("swift",123),("swift:other",11),("a\"b",3584),("a\\b",0)]),
        (1024,1025,vec![("A",1),("group",1023),("resource:plan",1)]),
    ] {
        let live:Ledger=entries.into_iter().map(|(name,n)|(name.to_string(),n)).collect();
        let mut input=vec![];
        for (key,n) in &live {
            super::put_word(&mut input,key);
            input.extend(n.to_le_bytes());
        }
        let product=(exe,bundle);
        let row=render(app,&live,product);
        println!("{}",json!(["output",app,input,exe,bundle,row]));
    }
}
