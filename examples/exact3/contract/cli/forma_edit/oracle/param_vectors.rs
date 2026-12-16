#[test]
fn fe_boundary_inputs(){
    use crate::fe_packet::{pack,put};
    use serde_json::json;
    use std::io::Write;
    let mut f=std::fs::File::create(std::env::var_os("FE_PARAMS").unwrap()).unwrap();
    let full=json!({"component":"C","name":"one","kind":"length","default":"a\n\"b","attrs":{"priority":4,"range":"0..10","label":"é","step":0.5,"control":"slider","group":"a","options":"a|b","help":"help"}});
    let mut inputs=vec![full.clone(),json!({}),json!({"component":"C"}),json!({"component":"C","name":"n"}),json!({"component":"C","name":"n","kind":"k"}),json!({"component":"C","name":"x","kind":"length","default":""})];
    for (k,v) in [("name",json!("")),("name",json!("0")),("kind",json!("-x")),("attrs",json!(null)),("attrs",json!({"foo":0})),("attrs",json!({"help":false})),("attrs",json!({"rang":1})),("attrs",json!({"step control":3})),("attrs",json!({"priority":0,"options":null}))]{
        let mut x=full.clone();
        x[k]=v;inputs.push(x);
    }
    for input in inputs {
        let mut data=Vec::new();pack(&mut data,&input);
        let mut ans=Vec::new();
        match line_of(&input){
            Ok(p)=>{
                ans.push(0);
                for s in [p.component,p.name,p.kind,p.default]{put(&mut ans,&s)}
                ans.extend((p.attrs.len() as u32).to_le_bytes());
                for (k,v) in p.attrs{put(&mut ans,&k);put(&mut ans,&v)}
            }
            Err(s)=>{ans.push(1);ans.extend(s.bytes())}
        }
        writeln!(f,"{}",json!([data,ans])).unwrap();
    }
    let p=line_of(&full).unwrap();
    let mut attrs=Vec::new();
    for (k,v) in &p.attrs{put(&mut attrs,k);put(&mut attrs,v)}
    for text in [
        "component C\n  view // body\n    column\n",
        "component C\n  view\n    column",
        "component D\n  view\n    column\n",
        "component C\n  params\n    one: length = \"0\"\n  view\n    column\n",
        "component C\n  params\n    two: length = \"2\"\n  view\n    column\n",
        "component C\n  params\n    one: length = \"1\"\n    two: length = \"2\"\n  view\n    column\n",
        "component C\n  params // header\n    one: length = \"0\"\n\n    // after\n\n  view\n    column\n",
        "component D\n  view\n    column\ncomponent C\n  view\n    column\n",
    ] {
        let file=contract_syntax::parse(text).unwrap();
        let (mut names,mut spans)=(Vec::new(),Vec::new());
        for c in &file.components{
            names.extend(c.name.bytes());
            spans.extend([0,c.span.line,c.name.len() as u32]);
            for q in &c.params.list{names.extend(q.name.bytes());spans.extend([1,q.span.line,q.name.len() as u32]);}
        }
        for adding in [true,false] {
            let answer=if adding{add(text,&p)}else{remove(text,&p.component,&p.name)};
            let mut ans=vec![u8::from(answer.is_err())];
            ans.extend(answer.unwrap_or_else(|e|e).bytes());
            writeln!(f,"{}",json!([text,names,spans,p.component,p.name,p.kind,p.default,attrs,adding,ans])).unwrap();
        }
    }
    for pad in [" ","  ","   ","    "] {
        let text=format!("component Card\n  params\n    size: length = \"1\"\n{pad}// keep\n  view\n    x\n");
        let parsed=contract_syntax::parse(&text).unwrap();
        let c=&parsed.components[0];
        let q=&c.params.list[0];
        let mut ans=vec![0];
        ans.extend(remove(&text,&c.name,&q.name).unwrap().bytes());
        writeln!(f,"{}",json!([text,b"Cardsize",[0,c.span.line,4,1,q.span.line,4],c.name,q.name,"","",[],false,ans])).unwrap();
    }
    // Compare edit behavior after the syntax owner supplies its spans.
    for (text,names,spans,adding) in [
        ("component C\n  params:\n    a: length = \"1\"\n  view:\n    x\n","Ca",&[0,1,1,1,3,1][..],false),
        ("component C\n  x = 1\ncomponent D\n  view\n    x\n","CD",&[0,1,1,0,3,1],true),
        ("component C\n\u{a0}view\n    x\n","C",&[0,1,1],true),
        ("component C\n  view:\n    x\n","C",&[0,1,1],true),
        ("component C\n  params\n    a: length = \"1\"\n  view\n    x\n","Ca",&[0,1,1,1,3,1],false),
    ] {
        let loan=projected::loan(names.as_bytes(),spans);
        let name=if adding{"n"}else{"a"};
        let p=ParamLine{component:"C".into(),name:name.into(),kind:"length".into(),default:"\"1\"".into(),attrs:vec![]};
        let answer=if adding{projected::add(&loan,text,&p)}else{projected::remove(&loan,text,"C",name)};
        let mut ans=vec![u8::from(answer.is_err())];
        ans.extend(answer.unwrap_or_else(|e|e).bytes());
        writeln!(f,"{}",json!([text,names.as_bytes(),spans,"C",name,p.kind,p.default,[],adding,ans])).unwrap();
    }
}
