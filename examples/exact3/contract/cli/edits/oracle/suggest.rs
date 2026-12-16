use contract::{edits::fixes_for_error,CompileError};
use contract_syntax::Span;
use serde_json::json;
fn emit(id:&str,text:&str,line:u32,a:u32,b:u32,msg:&str){
    let e=CompileError{pass:"type",id:id.into(),message:msg.into(),span:Span::at(line,a,b,0),file:None,related:Box::new([])};
    let fixes=fixes_for_error(&e,"app",text);
    assert!(fixes.len()<=1);
    let row=fixes.first().map(|f|{
        let r=&f.files[0].replacements[0];
        assert_eq!(f.applicability.as_str(),"possibly-wrong");
        (r.start,r.end,&r.text,&f.title)
    });
    println!("{}",json!([id,text,line,a,b,msg,row]));
}
fn main(){
    for s in ["x","  x + z ", " ","\t","é"]{
        for msg in ["satisfies `0..5`","satisfies `-2..+8","satisfies `..`","satisfies `0`","x","satisfies `1...5`"]{
            emit("type-refinement-unproved",s,1,1,s.len()as u32+1,msg);
        }
    }
    for s in ["out","out-"," ouT"," out","a out","out:",""]{emit("syntax-no-out-member",s,1,1,1,"");}
    for s in ["aria-level","(aria-level","( aria-level","text aria-level","text(\taria-level","text, \taria-level",
        "text( // note\n  aria-level","text x //,\n aria-level","(x,\r\n aria-level","//a\naria-level","\taria-level","hello"]{
        let line=s.lines().count()as u32;
        let a=s.lines().last().unwrap().find("aria-level").unwrap_or(0) as u32+1;
        emit("lower-level-without-heading",s,line,a,a+10,"");
    }
    for msg in ["", "typed hole `?` (", "typed hole `?` (x): expected `z`", "typed hole `?` (x): expected `z`; candidates: [x]"]{
        emit("type-hole","?",1,1,1,msg);
    }
    for name in ["x","x, y","","(none)","β","a,b","123"]{
        let msg=format!("typed hole `?` (x): expected `z`; candidates: [{name}]; in scope: (none)");
        emit("type-hole","?",1,1,1,&msg);
        emit("type-hole","x",1,2,2,&msg);
    }
    for s in ["app A uses []","app A uses [ \t ]","uses [a ]","uses [","uses []","app"]{
        for msg in ["declare `foo`","add `z`", "add `β` or declare `x`","declare ``","declare `a","no"]{
            emit("analyze-undeclared-capability",s,3,4,4,msg);
        }
    }
    for s in ["match x {}","match x { a => 2 }","match x { case X { ? }}","match x {","match x:","match x:\n  X:\n    ?\ny", "match x:\n  X: ?\n\n", "  match x:\n    a\n    b", "  match x:\n    x\n  y","\tmatch x:\n\tx"]{
        for msg in ["no", "missing value(s): `X`", "missing arm(s): `A`, `B`","missing arm(s): ``","x): `y`): `Z`","x): `Z"]{
            emit("type-match-nonexhaustive",s,1,s.find("match").unwrap() as u32+1,6,msg);
        }
    }
    emit("analyze-undeclared-capability","uses []",1,1,1,"declare `` or add `x`");
    emit("analyze-undeclared-capability","uses []",1,1,1,"declare `");
    emit("analyze-undeclared-capability","uses []",1,1,1,"add `");
    emit("analyze-undeclared-capability","uses []",1,1,1,"add ``");
    emit("type-match-nonexhaustive","",2,1,1,"x): `a`");
    emit("syntax-no-out-member","out",2,1,4,"");
    emit("type-match-nonexhaustive","=>{}",1,1,1,"x): `X`");
    emit("type-match-nonexhaustive","  match x {}",1,1,1,"x): `A`");
    emit("type-match-nonexhaustive","",1,1,1,"x): `X`");
    emit("type-match-nonexhaustive","match x:\n\n  X: ?\n",1,1,1,"x): `Z`");
    emit("type-match-nonexhaustive","match x:\n    \n",1,1,1,"x): `Z`");
    emit("none","out",1,1,4,"x");
    emit("type-hole","",2,1,1,"");
}
