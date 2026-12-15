fn commands(v:&mut String) {
    use contract_syntax::{Node,Expr,Span,Attr};
    use exact_plan::{builder::PlanBuilder,TypesId};
    let span=Span::default();
    let s=|name:&str|Expr::Str(name.into(),span);
    let valid=r#"{"viewCommand":{"tag":"a-b"}}"#;
    let mut cases=vec![valid;9];
    cases.extend([
        "", "{}", "[]", "{", "null", r#"{"viewCommand":2}"#,
        r#"{"viewCommand":{"tag":1}}"#,r#"{"viewCommand":{"tag":"a-b"}}x"#,
        r#"{"viewCommand":{"tag":"a-b","tag":null}}"#,
        r#"{"viewCommand":{"tag":"a-b"},"viewCommand":{}}"#,
        r#"{"viewCommand":{"tag":"other","tag":"a-b"}}"#,
        r#"{"\u0076iewCommand":{"t\u0061g":"a-b"}}"#,
        r#"{"viewCommand":{"tag":"x\uD83C\uDF1F"}}"#,
        r#"{"viewCommand":{"tag":"a-b","unused":[true,false,{"tag":"other"}]}}"#,
    ]);
    // serde_json::Value counts the outer object toward its nesting budget.
    let nested = [126, 127].map(|n| format!(
        r#"{{"viewCommand":{{"tag":"a-b"}},"other":{}0{}}}"#, "[".repeat(n), "]".repeat(n)));
    cases.extend(nested.iter().map(String::as_str));
    cases.extend([
        r#"{"viewCommand":{"tag":"a-b"},"other":1e308}"#,
        r#"{"viewCommand":{"tag":"a-b"},"other":1e309}"#,
        r#"{"viewCommand":{"tag":"a-b"},"other":"\udc00"}"#,
    ]);
    let invalid=cases.len();
    cases.extend([
        r#"{"viewCommand":{"tag":"a-\u+062"}}"#,
        r#"{"viewCommand":{"tag":"a-b"},"other":"\u+000"}"#,
        r#"{"viewCommand":{"tag":"a-b"},"other":"\u0000"}"#,
        "{}",valid,
    ]);
    for (i,json) in cases.into_iter().enumerate(){
        let mut b=PlanBuilder::new(exact_kernel_style::SCHEMA_DIGEST,0);
        let source=b.source("send",&[],TypesId(0));
        if i!=0{b.module(source,("iface","pkg"),"",true,false,"","",json);}
        let target=if i==1{s("")}else if i==2{Expr::Ident("id".into(),span)}else{s("here")};
        let args=if i==3 || i>=invalid+3{vec![]}else{vec![Expr::Call("go".into(),vec![Expr::NamedArg("target".into(),Box::new(target),span)],span)]};
        let n=Node::Element{tag:if i==4{"x-y".into()}else{"a-b".into()},positional:vec![],attrs:vec![Attr{name:"id".into(),value:s("here"),span,written:true}],children:vec![],instance:1,span};
        let view=match i{
            _ if i>=invalid+3=>vec![],
            5=>vec![n.clone(),n],6=>vec![],
            7=>vec![Node::Each{tag:1,var:"x".into(),index:None,list:s("list"),key:s("key"),body:vec![n],span}],
            _=>vec![n],
        };
        let mut data=vec![];
        let (call,fields,nodes,attrs)=projection::command(&mut data,&view,&args);
        let msg=crate::native::check_command(b.plan(),&view,"send",&args,span).err().map(|e|e.message).unwrap_or_default();
        writeln!(v,"command\t{}\t{}\t{}\t{}\t{}\t{}\t{call}\t{}",hex(&data),hex(json.as_bytes()),words(&fields),words(&nodes),words(&attrs),i!=0,if msg.is_empty() { "-".to_owned() } else { hex(msg.as_bytes()) }).unwrap();
    }
}
