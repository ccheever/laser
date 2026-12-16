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
    for names in [vec!["a.b.c"],vec!["ab","a","a.b"],vec![],vec!["root"],vec!["a.b","a-c","a","x","a.b.c","a.b.c.d","a.b-c","a.b","a.b.cc"],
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
fn emitted(){
    use crate::export as e;
    e::OUT.with(|t|t.borrow_mut().clear());
    for src in ["forma t\n\ntheme\n  a = #fff\n  b = a\n  n: number = 12\n",include!("dial_design.rs")]{
        let vocab=crate::Vocab::default();
        let f=crate::check(src,&vocab).unwrap();
        e::dtcg(&f,&vocab).unwrap();
    }
    let vocab=crate::common::vocab();
    for src in [include!("all_kinds.rs"),include_str!("../../tests/reference/apps/theme-fixture/app.forma")]{
        let f=crate::check(src,&vocab).unwrap();
        e::dtcg(&f,&vocab).unwrap();
        let mut seen=std::collections::BTreeSet::new();
        for t in &f.tokens{for v in &t.values{for dark in [false,true]{
            use crate::export_kinds as k;
            let Some(input)=k::value_row(v,dark,&vocab) else{continue};
            if !seen.insert(input.to_string()){continue}
            let mut raw=vec![0;4];json_wire(&input,&mut raw);
            let mut out=vec![];
            if let Some(w)=k::written(v,dark,&vocab){
                word(&mut out,k::TYPES.iter().position(|&t|t==w.ty).unwrap());
                json_wire(&w.value,&mut out);json_wire(&serde_json::Value::Object(w.exact),&mut out)
            }
            record(30,&raw,&[],&out)
        }}}
    }
    use crate::{export_kinds as k,Value as V,Type,Length};
    for v in [
        V::Type(Type{style:None,weight:None,size:Length::Em(1.25),leading:None,family:None}),
        V::Type(Type{style:Some("italic".into()),weight:Some(600),size:Length::Rem(1.125),leading:Some("normal".into()),family:None}),
        V::Shadow(crate::Shadows{text:false,list:vec![]}),
        V::Easing("steps(3)".into()),V::Duration(23.5),V::Length(Length::Named("absent".into())),
        V::Length(Length::Em(-2.0)),V::Number(-0.5),V::Family("New, system-ui".into()),
    ]{
        let mut raw=vec![0;4];json_wire(&k::value_row(&v,false,&vocab).unwrap(),&mut raw);
        let mut out=vec![];
        let w=k::written(&v,false,&vocab).unwrap();
        word(&mut out,k::TYPES.iter().position(|&t|t==w.ty).unwrap());
        json_wire(&w.value,&mut out);json_wire(&serde_json::Value::Object(w.exact),&mut out);
        record(30,&raw,&[],&out);
    }
    let mut seen=std::collections::BTreeSet::new();
    for (input,expected) in e::OUT.with(|t|t.take()){
        let key=serde_json::json!([input[2],input[4],input[6],input[7],input[8],input[9]]);
        if !seen.insert(key.to_string()){continue}
        let mut raw=vec![0;4];json_wire(&input,&mut raw);
        let mut out=vec![];word(&mut out,1);word(&mut out,0);json_wire(&expected,&mut out);
        record(24,&raw,&[],&out)
    }
}

fn read_kinds(){
    use crate::export_kinds as k;
    use serde_json::{Value as J,json};
    let case=|ty:&str,v:J,base:&J,exact:&J|{
        let mut raw=vec![0;4];
        json_wire(&k::read_packet(ty,&v,base,exact),&mut raw);
        let mut out=vec![];
        match k::read(ty,&v,base,exact){
            None=>word(&mut out,0),
            Some(text)=>{word(&mut out,1);out.extend(text.as_bytes())}
        }
        record(25,&raw,&[],&out)
    };
    for ty in ["dimension","duration","number","fontFamily","cubicBezier","typography","shadow","unknown"]{
        for v in [J::Null,json!(1.5),json!([]),json!({"unit":"em","value":1})]{
            case(ty,v,&J::Null,&J::Null);
        }
    }
    for unit in ["px","rem","s","ms","in"]{
        for ty in ["dimension","duration"]{
            case(ty,json!({"unit":unit,"value":0.0025}),&J::Null,&J::Null)
        }
    }
    for family in [json!(""),json!("1"),json!("AB1"),json!("_New -Test"),json!("A 7"),json!("a!"),json!("A \n"),json!("a\u{7f}"),json!("a\u{85}"),json!("a\""),json!("a\\"),json!(" 日本語"),json!("A 😀"),json!(["bad\n","x"]),json!(["x",false]),json!(["中 文","1&2",""])]{
        case("fontFamily",family,&J::Null,&J::Null)
    }
    for v in [json!([1,2]),json!([1,2,3,4]),json!([1,2,3,4,5]),json!([0.1,2.1,-3,4.75]),json!([1,2,null,4])]{case("cubicBezier",v,&J::Null,&J::Null)}
    let px=json!({"unit":"px","value":14});
    let base=json!({"fontWeight":400,"fontSize":px,"lineHeight":1.2,"fontFamily":"system-ui"});
    for exact in [json!({}),json!({"unsaid":["fontWeight","fontFamily","lineHeight"]}),json!({"leading":"tight","lossy":"title","fontStyle":"italic","unsaid":[null,"fontFamily"]})]{
        case("typography",base.clone(),&base,&exact);
        for key in ["fontWeight","fontFamily","fontSize","lineHeight"]{
            for value in [J::Null,json!(500),json!(400.0),json!("a,b")]{
                let mut v=base.clone();v[key]=value;
                case("typography",v,&base,&exact)
            }
        }
    }
    let mut updated=base.clone();updated["fontSize"]=json!({"value":1.1,"unit":"rem"});
    case("typography",updated,&base,&J::Null);
    let one=json!({"offsetX":px,"offsetY":px,"blur":px,"spread":px,"inset":true,"color":"red"});
    for exact in [json!({}),json!({"kind":"text-shadow","currentcolor":true})]{
        let mut other=one.clone();other["color"]=json!("blue");other["inset"]=json!(false);
        for v in [one.clone(),other.clone(),json!([one,other]),json!([other,one])]{
            case("shadow",v,&one,&exact)
        }
        let mut bad=other.clone();bad["color"]=J::Null;
        case("shadow",json!([one,one,one,one,one,one]),&one,&exact);
        case("shadow",json!([bad,one,other]),&one,&exact);
        case("shadow",json!([one,other,one]),&one,&exact);
        for key in ["offsetX","offsetY","blur","spread","color"]{
            let mut v=one.clone();v[key]=J::Null;case("shadow",v,&one,&exact)
        }
    }
}

fn rendered_cases(){
    use crate::fold::Half;
    use exact_color::{Space,Wide};
    for space in [Space::Srgb,Space::Oklch,Space::Oklab,Space::Lch,Space::Lab,Space::XyzD65,Space::DisplayP3Linear]{
        for c in [[0.0,0.0,-30.0],[0.5,-0.05,353.0],[0.5,0.1,-30.0],[10.0,0.5,500.0]]{
            let h=Half::Wide(Wide{space,c,alpha:0.4,missing:[false;4]});
            let mut raw=vec![];chalf(&mut raw,h);
            let mut out=vec![];
            cwide(&mut out,crate::export::rendered(h));
            record(26,&raw,&[],&out);
            let (value,loss)=crate::export::colour_json(h);
            let mut answer=vec![];word(&mut answer,loss as usize);json_wire(&value,&mut answer);
            record(21,&raw,&[],&answer)
        }
    }
}

fn kinds_operations(){
    use crate::{Vocab,export_kinds as k};
    use serde_json::{json,Value as J};
    let vocab=Vocab::default();
    let src="forma t\n\naxes\n  brand = x | y\n  dark-style = a | b  under scheme=dark\n\ntheme\n  t = 1px\n    when brand=y: 2px\n";
    let f=crate::check(src,&vocab).unwrap();
    let decl=&f.design.tokens[0];
    let tuples=crate::export::contexts(&f).chunks(2).map(|cs|(cs[0].modes.clone(),[cs[0].name.clone(),cs[1].name.clone()])).collect::<Vec<_>>();
    let under=["dark-style"];
    let branch=|m:&Vec<(String,String)>|crate::export::branch(decl,&under,m,false);
    for want in [[0,0,0,0],[1,1,2,2],[0,1,0,0],[2,3,4,5],[1,0,2,2],[0,0,3,3]]{
        let index=|c:&str|tuples.iter().position(|(_,pair)|pair.iter().any(|name|name==c)).unwrap();
        let ops=k::reimport_ops(decl,"t",&tuples,&under,&|c|want[index(c)]!=0,
            &|c|Some(("dimension".into(),json!({"value":want[index(c)],"unit":"px"}),J::Null)),
            &|_|(J::Null,J::Null),&branch,None,&vocab).unwrap();
        let mut rows=vec![json!(under),json!(decl.whens.iter().map(|w|&w.conds).collect::<Vec<_>>())];
        for ((m,_),v) in tuples.iter().zip(want){
            rows.push(json!([branch(m).map_or(0,|i|i+1),m,(v!=0).then(||format!("{v}px"))]))
        }
        let mut raw=vec![0;4];json_wire(&J::Array(rows),&mut raw);
        let mut out=vec![];
        for op in ops{
            let crate::Op::SetToken{when,value,..}=op else{panic!()};
            let mut pairs=vec![];
            for (a,b) in when{field(&mut pairs,a.as_bytes());field(&mut pairs,b.as_bytes())}
            field(&mut out,&pairs);field(&mut out,value.as_bytes())
        }
        record(31,&raw,&[],&out)
    }
    let px=json!({"unit":"px","value":1});
    let a=json!({"offsetX":px,"offsetY":px,"blur":px,"spread":px,"color":"red","inset":true});
    for exact in [json!({}),json!({"kind":"text-shadow"}),json!({"currentcolor":true})]{
        for key in ["color","offsetX","offsetY","blur","spread","inset"]{
            let mut b=a.clone();b[key]=json!("blue");
            let mut plain=a.clone();plain["inset"]=json!(false);
            let mut wrong=a.clone();wrong["offsetX"]=json!({"unit":"rem","value":1});
            let mut missing=a.clone();missing["color"]=J::Null;
            for (l,d) in [(plain.clone(),plain),(wrong.clone(),wrong),(missing,a.clone()),(json!([a]),json!([a,a])),(json!([a,a]),json!([a])),(a.clone(),b.clone()),(json!([a,b]),json!([a,a])),(a.clone(),json!([]))]{
                let c=k::read_packet("shadow",&l,&J::Null,&exact);
                let e=k::read_packet("shadow",&d,&J::Null,&exact);
                let mut raw=vec![0;4];json_wire(&json!([l,d,exact,c[4],e[4]]),&mut raw);
                let mut out=vec![];
                match k::shadow_sides(&l,&d,&exact){Some(v)=>{word(&mut out,1);out.extend(v.as_bytes())},None=>word(&mut out,0)}
                record(32,&raw,&[],&out)
            }
        }
    }
}

fn byte_colours(){
    use serde_json::{json,Value};
    let red=json!({"hex":"#FF0000","components":[1,0,0],"colorSpace":"srgb"});
    let mut rows=vec![red.clone(),Value::Null,json!({}),json!({"hex":"#+f0000","components":[15.0/255.0,0,0],"colorSpace":"srgb"})];
    rows.push(json!({"hex":"#0z0000","components":[256.0/255.0,0,0],"colorSpace":"srgb"}));
    rows.push(json!({"hex":"#ff0000","components":{"a":1,"b":0,"c":0},"colorSpace":"srgb"}));
    for alpha in [json!(1),json!(1.2),json!(null),json!("half"),json!(-0.001),json!(0.5),json!(0),json!(128.0/255.0)]{
        let mut v=red.clone();v["alpha"]=alpha;rows.push(v)
    }
    for hex in ["#ff0001","#zz0000","#ff000","#ff000000","!ff0000","#é0000","#+f0000"]{
        let mut v=red.clone();v["hex"]=json!(hex);rows.push(v)
    }
    for c in [json!([1,0]),json!([1,0,0,0]),json!([1,0,null]),json!([0,0,0]),json!([1,1,0]),json!([1,0.000000001,0])]{
        let mut v=red.clone();v["components"]=c;rows.push(v)
    }
    for v in rows{
        let mut s=vec![0;4];json_wire(&v,&mut s);
        record(34,&s,&[],crate::export::short_colour(&v).unwrap_or_default().as_bytes())
    }
}

fn dtcg_colours(){
    use serde_json::json;
    let mut values=vec![json!(null),json!("red"),json!("currentcolor"),json!("  rgb(0  0  0)  "),json!("?"),json!({"hex":"#fff"}),json!({"colorSpace":1}),json!({"components":false,"colorSpace":"srgb"})];
    for space in ["oklch","oklab","lch","lab","hsl","hwb","srgb","srgb-linear","display-p3","a98-rgb","prophoto-rgb","rec2020","xyz-d50","xyz-d65","xyz","wrong"]{
        for parts in [json!([0.25,0.1,0.5]),json!([1,0,0]),json!([0.00000001,0.5,1]),json!([1,null,0]),json!([1,2])]{
            values.push(json!({"components":parts,"colorSpace":space,"alpha":0.2,"hex":"#ff0000"}));
        }
    }
    for alpha in [json!(1.0),json!(0),json!(0.125),json!(0.5),json!(-0.01),json!("x")]{
        for hex in ["#010aFF","#abc","skyblue","bad"]{
            values.push(json!({"hex":hex,"alpha":alpha}))
        }
    }
    for v in values{
        let mut s=vec![0;4];json_wire(&v,&mut s);
        record(36,&s,&[],crate::import::dtcg::colour(&v).unwrap_or_default().as_bytes())
    }
}
