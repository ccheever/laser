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
    for s in ["length(x)", "length ( (x y) )","length(a + b)","length()","length(", "length x()","length x(y)","map(\"a\", b)","map(\"ab\\\",a\",c)", "length","length(x,y)",
        "length(a,b,c)", "length(x,)","length(,)","length(x\tz)", "length(x\n y)","map(xs)","map(x, y, z)",
        "map(x, [1,2], {a,b}, f(x,y))","map(x, \")\", \"a,b\", \"\\\",a\")", "map(x, ,z, )",
        "map (x )", "map((x + y),z)","map((x) y,z)","map(x (y),z)", "length(\"\")","map(x,]a,z)",
        "map(x, [a,b},z)", "map(x,\u{2003}z\u{2003})", "xxx(a,b)", "unknown(x)","(x)","length\u{2003}(é)"] {
        emit("syntax-method-form",s,1,1,2);
    }
    for s in ["text","  text a", "\ttext   ", "text \"hi\" testId=\"t\"", "text  [a b]  (x y)\tz","text foo//a ",
        "text /","text //", "text / /","text x //b", "text a { ", "text {", "text \"{//\" b { c ",
        "text \"a\\\"{ x\" v","text a\tb  c", "text x )", "text ) x", "text {{", "text x\r\n","text a=b (c d)",
        "text a\u{2003}b", "text x=\"a \\\"b c\" y", "text a=[x y] b=z", "text 'x y'","text \"a,b\" \"b\""]{
        emit("syntax-brace-call-parens",s,1,1,2);
    }
    emit("syntax-brace-call-parens","x\n  text \x60a b\x60 \x60a\\\x60 c\x60 y {  ",2,8,9);
    for s in ["list","list()","list(x)","list(  )","list\u{2003}(\n a )","list(","list(\")\")","list\n()","list(a(b))", "list(a)\nxx"] {
        emit("lower-list-virtualized",s,1,1,5);
    }
    emit("lower-list-virtualized","x",2,1,2);
    emit("other","",1,1,1);
}
