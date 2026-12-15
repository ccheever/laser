#[test]
fn fe_state_boundary_inputs(){
    use std::io::Write;
    let mut f=std::fs::File::create(std::env::var_os("FE_STATE").unwrap()).unwrap();
    for text in [
        "style S\n  color=\"red\"\n",
        "style S\n  :hover\n    opacity=(0.5)",
        "style S\n  :hover // note\n    // keep\n    opacity=0.5 // trailing\n",
        "style S\n  :hover\n    opacity=0.5\n    color=\"red\"\n",
        "style S\n  color=\"red\"\n  :active\n    opacity=0.5\n",
        "style S\n  :hover\n    opacity=-(0.5)\n",
        "style S\n  :hover\n    opacity=0.5  color=\"red\"\n",
        "style T\n  color=\"red\"\n",
    ]{
        let file=contract_syntax::parse(text).unwrap();
        let (header,names,attrs)=state_projection(file.styles.iter().find(|s|s.name=="S"));
        for (row,setting) in [("opacity",true),("opacity",false),("color",true),("a b",true)] {
            let value=if row=="color"{"\"green\""}else{"0.2"};
            let op=if setting{ContractOp::SetState{style:"S".into(),state:"hover".into(),row:row.into(),value:value.into()}}
                else{ContractOp::UnsetState{style:"S".into(),state:"hover".into(),row:row.into()}};
            let actual=state_edit(text,&op);
            let (code,raw)=match preformat(text,&op){
                Ok(raw)=>{
                    assert_eq!(actual,contract_syntax::fmt::format(&raw).map_err(|e|e.message));
                    (raw.len() as i64,raw)
                }
                Err(e)=>{
                    assert_eq!(actual,Err(e.clone()));
                    let code=if e.starts_with("no `style"){-6}else if e.ends_with("is no row's name"){-7}
                        else if e.contains("has no `"){-8}else{panic!("{e}")};
                    (code,String::new())
                }
            };
            writeln!(f,"{}",json!([text,names,attrs,header,"hover",row,value,setting,code,raw])).unwrap()
        }
    }
}
