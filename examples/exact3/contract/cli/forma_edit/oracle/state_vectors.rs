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
    projected_cases(&mut f);
}

// A projected style can describe inline rows even when the front end
// normalizes them. Run the original edit body with these source coordinates.
#[derive(Clone,Copy)]
struct TestSpan {line:u32,col:u32,end_col:u32}
impl TestSpan {fn span(&self)->Self{*self}}
struct TestAttr {name:String,span:TestSpan,value:TestSpan}
struct TestStyle {span:TestSpan,attrs:Vec<TestAttr>}
fn projected_cases(f:&mut std::fs::File) {
    use std::io::Write;
    for (text,action) in [
        ("style Card:\n  color = red\n  :hover:\n    color = blue\n","unset"),
        ("style Card\n  color = red\n  :hover\n    color = blue\n","unset"),
        ("style Card\n  color = red\n  :active color = blue\n","new"),
        ("style Card\n  color = red\n  :active\n    color = blue\n","new"),
        ("style Card\n  :hover color = (1\t)\n","set"),
        ("style Card\n  :hover color = (1 )\n","set"),
    ] {
        let mut names=Vec::new();
        let mut attrs=Vec::new();
        let mut style=TestStyle{span:TestSpan{line:1,col:1,end_col:6},attrs:vec![]};
        for (i,l) in text.lines().enumerate(){
            let Some(key)=l.find("color") else{continue};
            let word=if l.contains("red"){"red"}else if l.contains("blue"){"blue"}else{"1"};
            let name=if word=="red"{"color"}else if action=="new"{":active color"}else{":hover color"};
            let line=i as u32+1;
            let col=l.find(word).unwrap() as u32+1;
            let end_col=col+word.len() as u32;
            let span=TestSpan{line,col:key as u32+1,end_col};
            style.attrs.push(TestAttr{name:name.into(),span,value:TestSpan{line,col,end_col}});
            attrs.extend([line,span.col,line,col,end_col,names.len() as u32,name.len() as u32]);
            names.extend(name.bytes());
        }
        let setting=action!="unset";
        let value=if action=="new"{"green"}else{"2"};
        let op=if setting{ContractOp::SetState{style:"Card".into(),state:"hover".into(),row:"color".into(),value:value.into()}}
            else{ContractOp::UnsetState{style:"Card".into(),state:"hover".into(),row:"color".into()}};
        let (code,raw)=match projected(text,&op,&style){
            Ok(s)=>(s.len() as i64,s),
            Err(e) if e.contains("parentheses close on another line")=>(-5,String::new()),
            Err(e)=>panic!("{e}"),
        };
        writeln!(f,"{}",json!([text,names,attrs,1,"hover","color",value,setting,code,raw])).unwrap();
    }
}
