fn document_inputs(){
    use crate::import::dtcg as dt;
    for n in ["","A","foo/.json","a.json","path/to/A.JsOn",".jSoN","ájson","🐑.JSON","x.a.json/","x/y/a.json.json","C:\\a.b.Json"] {
        row(9,n,"",dt::stem(n).as_bytes());
        row(10,n,"",dt::set_id(n).as_bytes());
    }
    for a in ["", "Dark", "LIGHT", "  light\t", "\u{200b}dark","dark\u{2007}","A","DARKER"] {
        row(11,a,"",&[u8::from(dt::is_dark(a))]);
        for b in ["light","DARK","OTHER"," Light ", ""] {
            row(12,a,b,&[u8::from(dt::scheme(&[a.into(),b.into()]))]);
        }
    }
    for name in ["root.json","/root.json","x/y/doc","x//doc","a.json","x/doc","//doc"] {
        for path in ["",".","a/./b",".././a","/dir","../../more","../../../","./","a///b/../c","//","sp ace/..","🐤/../💻"] {
            let mut reply=Vec::new();
            match dt::sample_relative(name,path) {
                Ok(v)=>{u(&mut reply,0);reply.extend(v.as_bytes());}
                Err(why)=>{u(&mut reply,1);reply.extend(why.as_bytes());}
            }
            row(13,name,path,&reply);
        }
        for r in ["","#/sets","sets/a","#/sets/","#/sets/a","#/sets/a/","#/sets/abc~0~1q","../root.json#/sets/ok",
                  "../../root.json#/sets/c","../../../root.json#/sets/bad","root.json#/sets/1","root.json#/set/2",
                  "#/sets/q/r","../other#/sets/q","#/sets/a~01","#/sets/~/","##/sets/"] {
            let mut reply=Vec::new();
            match dt::sample_root(name,r,"root.json"){
                None=>u(&mut reply,0),
                Some(v)=>{u(&mut reply,1);reply.extend(v.as_bytes());}
            }
            row(14,name,r,&reply);
        }
    }
}
