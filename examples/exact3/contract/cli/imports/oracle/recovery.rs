use contract::CompileError;
use contract_syntax::{Hidden,Span};
#[path="refused.rs"] mod stock;
#[path="forward.rs"] mod adapted;
#[path="abi/imports.rs"] mod cli_k;
use std::hint::black_box;
use std::time::Instant;

fn error(id:&str,msg:&str,line:u32)->CompileError {
    CompileError{pass:"use",id:id.into(),message:msg.into(),span:Span::at(line,3,7,2),
        file:None,related:Box::new([])}
}

fn observe(id:&str,msg:&str,name:&str,kind:&str,member:bool,source:u32,line:u32,emit:bool) {
    let h=Hidden{name:name.into(),kind:kind.into(),component:member.then(||"App".into()),lines:Some((3,5))};
    let e=error(id,msg,line);
    let mut a=stock::Refused::default();
    a.hidden.push((source,h.clone()));
    let mut b=adapted::Refused::default();
    b.hidden.push((source,h));
    let answer=a.hides(&e);
    assert_eq!(answer,b.hides(&e),"{id} {msg} {kind} {member} {source} {line}");
    if emit {
        println!("{id}\t{msg}\t{name}\t{kind}\t{member}\t{source}\t{line}\t{answer}");
    }
}

fn recovery(){
    for (id,msg,name,kind,member) in [
        ("contract-use-unknown","`lib` declares no component, shape, style, function, keyframes, or timeline `x`; available","x","use",false),
        ("type-unknown-name","unknown name `x`!","x","routes",false),
        ("type-unknown","unknown type `x`","x","shape",false),
        ("syntax-unknown-component","unknown component `x`","x","component",false),
        ("type-unknown-component","unknown component `x`!","x","use",false),
        ("analyze-unknown-component","unknown component `x`","x","component",false),
        ("type-unknown-function","`x` is not in the stdlib roster","x","type",false),
        ("type-unknown-function","declare `routes` to use `x`","x","source",false),
        ("type-unknown-function","write `[]` for an empty list; `empty()` is only a resource's `else`","empty","fn",false),
        ("lower-unknown-class","`class=x`: no `style x` in this file","x","style",false),
        ("lower-animation-name","`animation` names `x`, and no `keyframes x` is declared","x","keyframes",false),
        ("syntax-call-target","`x` is no action","x","action",true),
        ("analyze-unknown-action","`x` is no action","x","state",true),
        ("type-unknown-command","`x` is no action","x","fn",false),
        ("type-assign-not-state","`x` is immutable","x","state",true),
        ("type-send-not-mutation","`x` is missing","x","mutation",true),
        ("type-refresh-not-resource","`x` is missing","x","resource",true),
        ("type-refreshes-not-resource","`x` is missing","x","resource",true),
        ("type-current-argument","`x` is missing","x","resource",true),
        ("type-pending-argument","`x` is missing","x","mutation",true),
        ("type-failed-argument","`x` is missing","x","resource",true),
        ("type-failure-argument","`x` is missing","x","mutation",true),
        ("route-unknown","route","path","fn",false),
        ("type-now-renamed",contract_syntax::idioms::NOW_REFUSED,"now","fn",false),
        ("type-refused-idiom","`replace(nav, location)` is the router's","replace","action",true),
        ("type-argument","`path()` expects a string, number, or `Id<T>`, given `x`","path","fn",false),
        ("type-argument","`path()` expects a string, number, bool, enum, or `Id<T>`, given `x`","path","use",false),
        ("type-argument","argument 2 of `x` expects a list","x","source",false),
        ("type-arity","`x` takes 0","x","action",true),
        ("type-other","`x` takes 0","x","action",true),
    ] {
        for (s,l) in [(2,3),(2,5),(2,2),(2,6),(1,3)] {
            observe(id,msg,name,kind,member,s,l,true);
        }
        observe(id,msg,"other",kind,member,2,4,true);
        observe(id,msg,name,kind,!member,2,4,true);
        observe(id,&format!("{msg}!"),name,kind,member,2,4,true);
        for k in ["state","mutation","action","resource","use","fn","shape","component","type","style","source","routes","keyframes","unknown"] {
            for m in [true,false] {
                for why in [msg,"", "unknown", &msg[1..]] {
                    observe(id,why,name,k,m,2,4,false);
                }
            }
        }
    }
    for name in include_str!("idioms.txt").lines(){
        let msg=contract_syntax::idioms::refusal(name).unwrap();
        observe("type-refused-idiom",&msg,name,"fn",false,2,4,true);
        observe("type-refused-idiom","",name,"fn",false,2,4,true);
    }
}

fn joins(){
    for data in 0..4 {
        for syntax in 0..4 {
            for whole in [true,false] {
                for later in 0..12 {
                    let mut a=stock::Refused::default();
                    let mut b=adapted::Refused::default();
                    a.whole=whole;
                    a.data_words=(0..data).map(|i|error("data","test",i)).collect();
                    a.errors=(0..syntax).map(|i|error("syntax","test",i)).collect();
                    a.hidden.push((2,Hidden{name:"n".into(),kind:"fn".into(),component:None,lines:None}));
                    b.whole=whole;
                    b.data_words=a.data_words.clone();
                    b.errors=a.errors.clone();
                    b.hidden=a.hidden.clone();
                    let rest:Vec<_>=(0..later).map(|i|match i%5{
                        0=>error("type-cannot-infer","no",i),
                        1=>error("type-arity","`n` takes 0",i),
                        2=>error("data","test",0),
                        3=>error("syntax","test",0),
                        _=>error("type-error","different",i)
                    }).collect();
                    let result=if later==0 {Ok(12)} else {Err(rest)};
                    assert_eq!(format!("{:?}",a.join(result.clone())),format!("{:?}",b.join(result)));
                }
            }
        }
    }
}

fn bench(){
    let mut a=stock::Refused::default();
    let mut b=adapted::Refused::default();
    a.errors=(0..96).map(|i|error("syntax","duplicate",i%32)).collect();
    b.errors=a.errors.clone();
    let measure=|k:bool| {
        let start=Instant::now();
        for _ in 0..2000 {
            let result=if k { black_box(&b).join(Ok(())) } else { black_box(&a).join(Ok(())) };
            assert_eq!(black_box(result).unwrap_err().len(),32);
        }
        start.elapsed().as_nanos()
    };
    println!("sample,rust_ns,k_adapter_ns,rust_repeat_ns");
    for i in 0..13{
        let first=measure(i%2==1);
        let second=measure(i%2==0);
        let (r,k)=if i%2==1 {(second,first)} else {(first,second)};
        println!("{i},{r},{k},{}",measure(false));
    }
}

fn main(){
    if std::env::args().nth(1).as_deref()==Some("bench"){bench();return}
    recovery();
    joins();
}
