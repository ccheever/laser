#[test]
fn fe_request_boundary_inputs(){
    use crate::fe_packet::{files,pack,put};
    use crate::forma_ops::*;
    use std::io::Write;
    let mut f=std::fs::File::create(std::env::var_os("FE_REQUESTS").unwrap()).unwrap();
    fn opt(dst:&mut Vec<u8>,v:Option<String>){
        if let Some(s)=v{put(dst,&s)}else{dst.extend(u32::MAX.to_le_bytes())}
    }
    let mut record=|mode:&str,s:&[u8],key:&str,result:Result<Vec<u8>,Value>|{
        let mut b=vec![u8::from(result.is_err())];
        match result {Ok(v)=>b.extend(v),Err(e)=>b.extend(e["message"].as_str().unwrap().bytes())}
        writeln!(f,"{}",json!([mode,s,key,b])).unwrap();
    };
    for v in [json!(null),json!({}),json!({"pairs":[]}),json!({"pairs":1}),json!({"pairs":[{}]}),
        json!({"pairs":[{"file":"a","before":0}]}),json!({"pairs":[{"file":"a","after":[] }]}),
        json!({"pairs":[{"file":"a","before":"é","after":null},{"file":"b","after":"b"}]}),
        json!({"pairs":[{"file":"a"},{"file":"z","before":false}]})] {
        let mut s=vec![];
        pack(&mut s,&v);
        record("pairs",&s,"",pairs(&v).map(|xs|{
            let mut b=vec![];
            for (p,a,c) in xs{put(&mut b,&p);opt(&mut b,a);opt(&mut b,c)}
            b
        }));
    }
    for v in [json!({}),json!({"files":null}),json!({"files":1}),json!({"files":"ab"}),json!({"files":{}}),
        json!({"files":{"a":"x","b":0}}),json!({"files":{"y":"yy","a":"xx","é":"☃"}})]{
        let mut s=vec![];
        pack(&mut s,&v);
        record("seen",&s,"files",seen_files(&v,"files").map(|xs|{
            let mut b=vec![];
            for (p,d) in xs{put(&mut b,&p);put(&mut b,&d)}
            b
        }));
        for need in [true,false]{
            let r=if need{required(&v,"files").map(Some)}else{optional(&v,"files")};
            record(if need{"required"}else{"optional"},&s,"files",r.map(|x|{let mut b=vec![];opt(&mut b,x);b}));
        }
    }
    for items in [&[][..],&[("z","1"),("a","2"),("m","3"),("b","4")],&[("x","1"),("x","2"),("","3"),("xx","4"),("é","5")]]{
        let list:Vec<_>=items.iter().map(|(p,d)|(p.to_string(),String::new(),d.to_string())).collect();
        let mut b=vec![];
        for (p,d) in files_json(&list).as_object().unwrap(){put(&mut b,p);put(&mut b,d.as_str().unwrap())}
        record("files",&files(&list),"",Ok(b));
    }
}
