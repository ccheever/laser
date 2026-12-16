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
