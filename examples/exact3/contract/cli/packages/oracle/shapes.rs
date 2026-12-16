use super::{json, Value, Span};
use contract_syntax::TypeExpr;

fn ty(mut value:&TypeExpr)->Value {
    let mut tokens=Vec::new();
    loop {
        match value {
            TypeExpr::Option(inner,_)=>{tokens.push(json!(3));value=inner;}
            TypeExpr::List(inner,_)=>{tokens.push(json!(4));value=inner;}
            TypeExpr::Enum(items,_)=>{tokens.push(json!(items));break;}
            TypeExpr::Named(name,_)=>{tokens.push(json!(name));break;}
            _=>panic!("other declaration type")
        }
    }
    Value::Array(tokens)
}

fn emit(src:&str) {
    let v:Value=serde_json::from_str(src).unwrap();
    let result=super::declaration::shape_input(&v, Span::default());
    let answer=match result {
        Err(err)=>json!(err),
        Ok(shapes)=>Value::Array(shapes.iter().map(|shape| {
            let fields:Vec<_>=shape.fields.iter().map(|f|json!([f.name,ty(&f.ty)])).collect();
            json!([shape.name,fields])
        }).collect())
    };
    println!("{}",json!([src,answer]));
}
pub fn cases(){
    for s in ["{}","null",r#"{"shapes":null}"#,r#"{"shapes":[]}"#,r#"{"shapes":{"S":[]}}"#,
              r#"{"shapes":{"S":{}}}"#,r#"{"shapes":{"S":{"record":{}}}}"#,
              r#"{"shapes":{"Z":{"k":"unit"},"A":{"ø":"number","a":"bool","a":"enum<a | b>"}}}"#,
              r#"{"shapes":{"S":{"record":{"type":"number"},"z":"string"}}}"#,
              r#"{"shapes":{"S":{"record":"number"}}}"#] {emit(s);}
    for field in [json!({"type":"path","list":true,"optional":true}),json!({"type":"path","optional":true}),
                  json!({"type":"path","optional":false}),json!({"type":"path","or":"bytes"}),
                  json!({"type":"path","or":true}),json!({"type":"path","or":"str"}),
                  json!({"type":"string","maxBytes":99}),json!({"type":"number","min":1}),
                  json!({"type":0}),json!({}),json!(true),json!(null),json!(""),json!([]),
                  json!("bad"),json!("enum<>"),json!("enum<  X | >"),json!("option<enum<a | b>[]>"),
                  json!("option< Foo_1 >[]"),json!("json<Bad>"),json!("json<string>"),
                  json!("handle<Thing>"),json!("string|bytes"),json!("unit"),json!("bool"),json!("A9")] {
        emit(&json!({"shapes":{"A":{"p":field}}}).to_string());
        emit(&json!({"shapes":{"A":{"record":{"k":field}}}}).to_string());
    }
}
