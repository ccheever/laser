use contract::{edits::fixes_for_error,CompileError};
use contract_syntax::Span;
use serde_json::json;
fn emit(id:&str,text:&str,line:u32,a:u32,b:u32){
    let e=CompileError{pass:"type",id:id.into(),message:String::new(),span:Span::at(line,a,b,0),file:None,related:Box::new([])};
    let fixes=fixes_for_error(&e,"app",text);
    assert!(fixes.len()<=1);
    let row=fixes.first().map(|f|{
        let r=&f.files[0].replacements[0];
        assert_eq!(f.applicability.as_str(),"machine-applicable");
        (r.start,r.end,&r.text,&f.title)
    });
    println!("{}",json!([id,text,line,a,b,row]));
}
fn main(){
    for (kind,text,a,b) in [
        ("fn-return",":",1,2), ("fn-return"," x:",3,4),("fn-return","->",1,2),("fn-return","::",1,3),
        ("boolean-op","and",1,4), ("boolean-op","or",1,3),("boolean-op","not \t value",1,4),("boolean-op","not",1,4),
        ("boolean-op","x ?? and ",2,2),("boolean-op","or.abc",1,4),("boolean-op","!",1,1),("boolean-op","not\ny",1,4),
        ("boolean-op","not-a",1,6),("boolean-op","xor",1,4),("boolean-op","or0",1,4),
        ("else-if","else if",1,5), ("else-if","else\t if {",1,5), ("else-if","elseif-",1,1),("else-if","else ifé",1,1),
        ("else-if","else if_",1,5), ("else-if","else if2",1,5),("else-if","else ifX",1,5),("else-if","else ifZ",1,5),
        ("else-if","else ifa",1,5),("else-if","else ifz",1,5),("else-if","else if9",1,5),("else-if","else ifA",1,5),
        ("else-if","else if0",1,5), ("else-if","else i",1,2),("else-if","else\nif",1,2), ("else-if","els",1,3),
        ("other","not",1,4),
    ] {emit(&format!("syntax-legacy-{kind}"),text,1,a,b);}
    let id="type-legacy-record-copy";
    let source=include_str!(concat!(env!("CARGO_MANIFEST_DIR"),"/tests/it/migrate.rs"));
    let first=source.split_once("let before = r#\"").unwrap().1.split_once("\"#;").unwrap().0;
    for (i,line) in first.lines().enumerate(){
        for (a,_) in line.match_indices("Entry("){emit(id,first,i as u32+1,a as u32+1,a as u32+6);}
    }
    for s in ["R","R()","R(","R(x","R nope","R ( x )","R(a.b)","R(a+b,c=42)","R( )","R(,x=1)",
        "R(a,)","R(a,  )","R(a,,)","R(a, a)","R(a,x==a)","R(a,x=)","R(a,x=1,,y=2)","R(a,0=1)",
        "R(a,x=1,)","R(a,x=1, )","R( x, a=2, b =  3)","R(a, x=\t3 )","R(x, y=\u{2003}2)",
        "R(\n  a, x=1\n)","R //x\n(a)","R(aa //x\n, y=\n 5)","R(a], x=1)","R(a, x=] )",
        "R([1,2],x={a:1,b:2})","R(fn(a,b),x=foo(1,2), y=\"a),b\")","R(x,y=`a,b`)","R(x,y=`a ${f(1,2)}`)",
        "R(a, x //test\n = 3)","R(a, x=1, //trailing\n)","R(a,b=1) more","R(  foo-bar,hello=123)",
        "R(é, x=6)","R(\u{2003}x\u{2003}, y=1)","R(\r\n x ,\r\ny=1,\r\n)"] {
        emit(id,s,1,1,2);
    }
    emit(id,"(x)",0,1,2);
    emit(id,"R(x)",2,1,2);
    let mut seed=79031u32;
    for _ in 0..32{
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let arg=["a","a.b","\n b","f(1,2)"][(seed%4) as usize];
        let field=["x=1"," y=2,","x=\"é\"","p="][((seed>>8)%4) as usize];
        emit(id,&format!("R({arg},{field})"),1,1,2);
    }
}
