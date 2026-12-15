#[test]
fn fe_selection_boundary_inputs(){
    use std::io::Write;
    let mut f=std::fs::File::create(std::env::var_os("FE_SELECTION").unwrap()).unwrap();
    let sample="style S\n  color=\"red\"\ncomponent C\n  view\n    Text(text=\"ok\")\n";
    contract_syntax::parse(sample).unwrap();
    let mut texts=vec![("x.contract".to_owned(),sample.to_string()),("bad.contract".to_owned(),"!".into()),("a.forma".to_owned(),sample.to_string())];
    fn result(r:Result<String,Value>)->Vec<u8>{
        let mut b=vec![u8::from(r.is_err())];
        b.extend(match r{Ok(t)=>t.into_bytes(),Err(e)=>e["message"].as_str().unwrap().as_bytes().to_vec()});
        b
    }
    for i in 0..2 {
        let snap:Vec<_>=texts.iter().map(|(p,t)|(p.clone(),t.clone(),String::new())).collect();
        for (component,name,named) in [(false,"S",None),(true,"C",None),(false,"T",None),(true,"D",None),(false,"T",Some("x.contract")),(false,"S",Some("")),(true,"C",Some("a.forma")),(true,"C",Some("other.contract"))]{
            let op=if component{ContractOp::RemoveParam{component:name.into(),name:"d".into()}}
                else{ContractOp::SetStyleRow{style:name.into(),row:"color".into(),value:"0".into()}};
            let selected=file_of(named,&op,&texts);
            let data=declarations(&texts,named.is_none());
            if let Ok(path)=&selected{
                let answer=files(vec![(named.map(String::from),op)],&snap).map(|_|String::new());
                writeln!(f,"{}",json!([declarations(&texts,false),path,result(answer)])).unwrap();
            }
            writeln!(f,"{}",json!([data,named,name,component,result(selected)])).unwrap();
        }
        texts.push((format!("{i}.contract"),sample.into()));
    }
}
