//! Compare whole results at the public boundary, including synthetic
//! values, inverses, ordering, refusals, and real publication failures.
use exact_forma::*;
use std::path::Path;

fn set(value:&str)->Op{
    Op::SetToken{name:"ink".into(),when:vec![],value:value.into(),at:None,comment:None}
}

fn transaction_cases(){
    let v=Vocab::default();
    let a="forma t\n\ntheme\n  ink = #112233  scheme=fixed\n  radius = 4px\n";
    let b="forma t\n\ntheme\n  ink = #010203  scheme=fixed\n";
    let files=[("z".into(),a.into()),("a".into(),b.into()),("idle".into(),b.into())];
    let r=Retention{native_params:["Ink".into()].into(),folded:["radius".into()].into(),..Default::default()};
    println!("roots {:?}",r.clone().retain_native_params(&parse(a).unwrap()));
    for kind in [Kind::Color,Kind::Number]{
        println!("keeps {:?} {:?}",r.keeps(&parse(a).unwrap(),"ink",None,kind),r.keeps(&parse(a).unwrap(),"ink",Some("canvas"),kind))
    }
    println!("classes {} {}",Class::Live.name(),Class::Rebuild.name());
    for strict in [true,false]{
        let exprs=[("ink".to_owned(),true),("missing-expression".to_owned(),strict)];
        for expressions in [&exprs[..0],&exprs[..1],&exprs[..]]{
            for retention in [None,Some(&r)]{
                let app=Synthetic{file:"z",exprs:expressions,retention,params:&params::NONE};
                for value in ["#112233","#abcdef","ink","invalid-value","color(--app 0.5 0.2 0.4)"]{
                    let ops=[("z".into(),set(value)),("a".into(),set("#abbccd"))];
                    let result=plan(&files,&ops,&v,false,app);
                    println!("plan {result:?}");
                    if let Ok(p)=result{
                        let mut undo=vec![];
                        let mut written=vec![];
                        for (name,text,inverse) in p.files{
                            written.push((name.clone(),text));
                            undo.extend(inverse.into_iter().map(|op|(name.clone(),op)))
                        }
                        println!("undo {:?}",plan(&written,&undo,&v,true,app))
                    }
                }
            }
        }
    }
    let app=Synthetic{file:"z",..Default::default()};
    for op in [Op::RemoveToken{name:"radius".into()},
        Op::AddAxis{name:"m".into(),values:vec!["one".into(),"two".into()],under_dark:false}]{
        println!("shape {:?}",plan(&files,&[("z".into(),op)],&v,false,app));
    }
    println!("missing {:?}",plan(&files,&[("other".into(),set("#fff"))],&v,false,app));
    // Even in a comment-like position inside a literal, the original
    // session conservatively treats a profile marker as structural.
    for src in [
        "forma t\n\ntheme\n  ink = #123  scheme=fixed\n  face: family = \"color(--brand)\"\n",
        "forma t\n\ntheme\n  ink = #123  scheme=fixed\n  type.title = 1rem \"color(--brand)\"\n"
    ]{
        println!("profile {:?}",plan(&[("z".into(),src.into())],&[("z".into(),set("#ccc"))],&v,false,app));
    }
}

fn writer(){
    let path=Path::new("local.forma");
    let temp=path.with_extension("forma.edit");
    let before="forma local\r\n\r\ntheme\r\n  ink = #112233  scheme=fixed\r\n";
    let v=Vocab::default();
    std::fs::write(path,before).unwrap();
    for value in ["#112233","invalid-colour","#999999"]{
        let reply=set_token_file(path,"ink",value,&v,|_|Ok(()));
        println!("write {reply:?} {:?}",reply.as_ref().ok().map(FileEdit::changed_lines));
        println!("bytes {:?}",std::fs::read_to_string(path));
        std::fs::write(path,before).unwrap();
    }
    println!("refused {:?}",set_token_file(path,"ink","#666666",&v,|_|Err("host refused \u{301}".into())));
    println!("race {:?}",set_token_file(path,"ink","#888888",&v,|_|{
        std::fs::write(path,"another writer").unwrap();Ok(())
    }));
    println!("concurrent {:?} {}",std::fs::read_to_string(path),temp.exists());
    std::fs::write(&temp,"occupied").unwrap();
    println!("exclusive {:?} {:?}",write_file(path,"another writer","candidate"),std::fs::read_to_string(&temp));
    std::fs::remove_file(&temp).unwrap();std::fs::remove_file(path).unwrap();
    println!("read {:?}",set_token_file(path,"ink","#fff",&v,|_|Ok(())));
    println!("directory {:?}",write_file(Path::new("."),"old","new"));
    #[cfg(unix)]{
        std::os::unix::fs::symlink("absent.forma",path).unwrap();
        println!("symlink {:?}",write_file(path,"before","after"));
        std::fs::remove_file(path).unwrap()
    }
}
fn main(){
    transaction_cases();
    writer();
    let d=parse("forma t\n\naxes\n  mode = a | b | c\n\ndials\n  x: length = 4px\n\ntheme\n  t = 3px\n    when mode=b: 6px\n    when mode=c: 8px\n  edge = 2px\n\nparams\n  Card.r = 0px\n").unwrap();
    println!("what {} {}",history::What::Token.name(),history::What::Param.name());
    let mut state=2567u64;
    let mut next=|n:usize|{state^=state<<13;state^=state>>7;state^=state<<17;state as usize%n};
    let mut sample=||{
        let mut a=d.clone();
        let t=&mut a.tokens[0];t.value.value=["0"," 4px ","x"," \u{a0}abc\u{2003}"][next(4)].into();
        if next(2)==0{t.kind=Some("length".into())}
        if next(2)==0{t.meta.push(("m".into(),"quoted \" words".into()))}
        t.whens.truncate(next(3));if next(2)==0{t.whens.reverse()}
        if next(2)==0{t.whens.iter_mut().for_each(|w|w.value.value="3px".into())}
        if next(3)==0{a.tokens.remove(0);}
        if next(3)==0{a.tokens.reverse()}
        if next(5)==0{a.exports=Some(a.tokens.iter().map(|t|t.name.clone()).collect())}
        if next(2)==0{a.params[0].name.value="app#Card.r".into()}
        if next(2)==0{a.params[0].value.value="7px".into()}
        if next(3)==0{a.params.clear()}
        if next(3)==0{a.dials[0].value.value="9px".into()}
        if next(3)==0{a.dials.clear()}
        let axis=&mut a.axes[0];
        axis.values=["abc","ca","axbc","b","yx","cba","bac","acbd","abcde"][next(9)].chars().map(|v|v.to_string()).collect();
        axis.under_dark=next(4)==0;
        if next(6)==0{a.axes.clear()}
        a
    };
    let count=if std::env::var_os("FORMA_BRIEF_SAMPLE").is_some(){2}else{1000};
    for i in 0..count{
        let (a,b,c)=(sample(),sample(),sample());
        println!("history {i} {:?} {:?}",history::edits(Some(&a),Some(&b)),history::revert(&a,&b,&c));
    }
}
