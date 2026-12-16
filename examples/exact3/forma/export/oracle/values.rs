// colour codec
fn values(){
    use crate::{export_dials as d,export_kinds as k};
    for s in ["foo","éfooé","_Foo","Foo.","a.foo","-foo","foo_","foo-","foo9","0foo","foo-Foo(foo)","", "É", "x","a.a.a"]{
        for n in ["","foo","a.a"]{record(8,s.as_bytes(),n.as_bytes(),&[d::names(s,n) as u8])}
    }
    for s in ["#fff","#ff000080","rgb(255 0 0)","currentColor","color(display-p3 0.5 0 1)","oklab(0.3 none -0.1)","bad"]{
        let mut out=vec![];
        if let Some(w)=d::read_css(s){cwide(&mut out,w)}
        record(9,s.as_bytes(),&[],&out);
    }
    for (a,b) in [("#fff","WHITE"),("#fff","red"),("bad","BAD"),("bad","bag"),("rgb(0 0 0 / 0)","rgb(0 0 0 / 0.0001)"),("bad","blue"),("blue","bad"),("rgb(1 2 3)","#010203")]{
        record(10,a.as_bytes(),b.as_bytes(),&[d::same(a,b) as u8])
    }
    for s in ["linear","ease","ease-in","ease-out","ease-in-out"," linear","cubic-bezier(0.2,0,0,1)"," cubic-bezier(1e-1, 0, -1, 0.4) ","cubic-bezier()","cubic-bezier(1,2,3)","cubic-bezier(1,2,3,4,5)","cubic-bezier(1,,3,4)","steps(3)"]{
        let mut out=vec![];
        if let Some(v)=k::keyword_curve(s).or_else(||k::bezier(s)){for x in v{out.extend(x.to_le_bytes())}}
        record(11,s.as_bytes(),&[],&out)
    }
    for s in ["","a,","a, b","\"a,b\",'c,d', e","'abc","\u{2002} f, ''","''a\"b'","\"Inter\", system-ui"]{
        let mut out=vec![];
        for item in k::members(s){field(&mut out,item.as_bytes())}
        record(12,s.as_bytes(),&[],&out)
    }
    for (a,b) in [("1.0","1"),("1","1.0"),(r#""\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000""#,"0"),("0",r#""\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000""#),("1","2"),("1","-1"),("-1","-1.0"),("18446744073709551615","18446744073709551615"),("true","false"),("null","false"),("[]","{}"),("[[],1]","[[1]]"),("[1,2]","[1]"),("1","true"),(r#"{"a":[1,2]}"#,r#"{"a":[1.0,2]}"#),(r#"{"a":"b"}"#,r#"{"a":"c"}"#)] {
        let a=serde_json::from_str(a).unwrap();let b=serde_json::from_str(b).unwrap();
        let mut s=vec![0;4];let mut x=vec![0;4];json_wire(&a,&mut s);json_wire(&b,&mut x);
        record(13,&s,&x,&[k::alike(&a,&b) as u8])
    }
}

fn documents(){
    use serde_json::{Value,json,Map};
    let tape=|v:&Value|{let mut s=vec![0;4];json_wire(v,&mut s);s};
    let pretty=|v:&Value|record(20,&tape(v),&[],format!("{}\n",serde_json::to_string_pretty(v).unwrap()).as_bytes());
    for names in [vec![],vec!["root"],vec!["a.b","a-c","a","x","a.b.c","a.b.c.d","a.b-c","a.b","a.b.cc"],
        vec!["c.b","c.a","b","b.b","z","y.z","a.z","a.x.y","a.x","a","c.b.c"],vec!["d","d.a","d.a.b","d.a.c","d.b","c","z"]]{
        let mut tree=Map::new();
        let mut rows=vec![];
        for (i,name) in names.iter().enumerate(){
            let token=json!({"$value":i,"$type":"number"});
            let group=names.iter().any(|other|other.starts_with(&format!("{name}.")));
            crate::export::insert(&mut tree,name,group,token.clone());
            rows.push(json!([name,token]));
        }
        let expected=Value::Object(tree);
        record(19,&tape(&json!(rows)),&[],&tape(&expected));
        pretty(&expected)
    }
    for v in [json!([{},[],null,true,false,0,-5,-0.0,1.0,1e-6,1e20,1e14,1e-20,f64::MAX,f64::MIN_POSITIVE,u64::MAX,i64::MIN]),
        json!({"a\t\r\n":"\u{0}é\\\"🦀","b":[[{"a":2.25}]]}),json!(0.5),json!(""),json!({})]{pretty(&v)}
}
fn colours(){
    use crate::fold::Half;
    use exact_color::Parsed;
    for css in ["#eecc0011","transparent","rgba(1,2,3,0.5)","color(srgb 1.1 0 0)","color(srgb 2 2 2)",
        "color(display-p3 1 0.5 0 / 0.8)","color(xyz-d50 0 1 0)","color(xyz-d65 -0.03 1 1)",
        "lab(80 2 -10)","lch(40 29 -60)","oklch(0.3 0.2 391)","oklab(0.5 none 0.1)","oklab(1 0 0)","oklab(0 0 0)"] {
        let h=match exact_color::parse(css).unwrap(){Parsed::Legacy(c,_)=>Half::legacy(c),Parsed::Wide(w)=>Half::Wide(w),_=>unreachable!()};
        let mut raw=vec![];chalf(&mut raw,h);
        let (v,loss)=crate::export::colour_json(h);
        let mut out=vec![];word(&mut out,loss as usize);json_wire(&v,&mut out);
        record(21,&raw,&[],&out);
        for s in [css,"black","bad"]{
            let answer=crate::export::reads_as(&serde_json::json!(s),h);
            record(22,&raw,s.as_bytes(),&[answer as u8])
        }
    }
}
fn resolver(){
    use crate::export as e;
    for src in ["forma demo\n\ntheme\n  x = #fff\n",include!("dial_design.rs"),"forma t\n\naxes\n  x = a | b\n\ntheme\n  token = #aaa\n"]{
        let vocab=crate::Vocab::default();
        let f=crate::check(src,&vocab).unwrap();
        let doc:serde_json::Value=serde_json::from_str(&e::dtcg(&f,&vocab).unwrap()).unwrap();
        let rows=doc["modifiers"]["mode"]["contexts"].as_object().unwrap().iter().map(|(k,v)|(k.clone(),v[0].clone())).collect();
        let input=e::doc_packet(&f,&e::contexts(&f),serde_json::from_str(&f.ir()).unwrap(),rows);
        let mut raw=vec![0;4];json_wire(&input,&mut raw);
        let mut expected=vec![0;4];json_wire(&doc,&mut expected);
        assert!(expected.len()<=32768);
        record(23,&raw,&[],&expected);
    }
}
