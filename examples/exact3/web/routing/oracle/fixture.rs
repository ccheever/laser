// This binary links the original web library and the original plan and
// contract libraries. Private routing functions come from verbatim spans.
use exact_plan::{Value,TypeKind,launch_set::{Launch as Term,LaunchSet}};
use exact_static_web::sanitize;
use serde_json::json;
use std::path::Path;
include!("terms_ref.rs");

fn visit(t:&Term) {
    let mut packet=Terms::default();
    packet.encode(t);
    for (kind,ty) in [TypeKind::String,TypeKind::Number,TypeKind::Bool].into_iter().enumerate() {
        let js=js_for_kind(t,ty);
        println!("{}",json!(["js",packet.words,packet.text,kind,js]));
    }
    for (name,places) in [("archive",None),("detail",None),("notes",Some(&[][..])),("note",Some(&[0][..])),("items",Some(&[1][..]))] {
        let v=decide(t,places,name).1;
        let result=match v {
            None=>0,Some(Value::Bool(false))=>1,Some(Value::Bool(true))=>2,
            Some(v) if v.as_str()==Some("")=>3,
            Some(v) if v.as_str()==Some(name)=>4,
            _=>continue,
        };
        println!("{}",json!(["gate",packet.words,packet.text,name,places,result]));
    }
}

fn main() {
    let root=std::env::var("RUST_TREE").unwrap();
    let root=Path::new(&root);
    for path in ["apps/notes/app.contract","apps/shop/app.contract","web/tests/route-requests/route-gate.contract",
        "web/tests/route-requests/app.contract","web/tests/route-requests/ordering.contract"] {
        let (plan,_)=contract::compile_path_mapped(&root.join(path)).unwrap();
        let set=LaunchSet::<String>::derive(&plan);
        for row in &set.rows {
            visit(&row.gate);
            for (_,t) in &row.args {visit(t);}
        }
    }
    let source=std::fs::read_to_string(root.join("web/tests/route-requests/route-gate.contract")).unwrap();
    let gate=r#"route.name == "detail" && query != "mute""#;
    assert_eq!(source.matches(gate).count(),1);
    for expr in [r#"query != "mute" && route.name == "detail""#,r#"query == "a" || route.name == "detail""#,r#"route.name == "detail" || query == "a""#] {
        let plan=contract::compile(&source.replace(gate,expr)).unwrap();
        visit(&LaunchSet::<String>::derive(&plan).rows[0].gate);
    }
    let a=Term::Param(0);
    let b=Term::Param(1);
    let eq=Term::Eq(Box::new(a.clone()),Box::new(b.clone()));
    for t in [a,b,eq.clone(),Term::Not(Box::new(eq)),Term::Query("token".into()),
        Term::Literal(Value::str("<x>-->\"\\\u{2028}\u{2029}雪")),
        Term::Literal(Value::Number(-0.0)),Term::Literal(Value::Number(-42.5)),
        Term::Literal(Value::Number(1e-10)),Term::Record(vec![("a".into(),Term::Param(7)),("b".into(),Term::RouteName)]),
        Term::OptSome(Box::new(Term::Query("x".to_string())))] {visit(&t);}
    for raw in [""," ","/"," / ","//","\\","\\/","/\\","\\\\","/a#b"," a:/b","?a","#/","\t/","/x?q=1","  /雪  # //"] {
        println!("{}",json!(["path",raw,is_path_href(raw)]));
    }
}
