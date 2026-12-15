use contract_syntax::{Expr, Span, Stmt};
use contract_lower::expr::command_args;

fn save(name: &str, args: &[Expr]) {
    let mut keys = Vec::new();
    let mut refs = Vec::new();
    for arg in args {
        refs.push(arg);
        if let Expr::NamedArg(k,v,_) = arg {
            refs.push(v.as_ref());
            keys.push(k.as_str());
        } else {
            refs.push(arg);
            keys.push("-");
        }
    }
    let answer: Vec<_> = command_args(name, args).into_iter().map(|v| {
        v.map(|x| refs.iter().position(|r| std::ptr::eq(*r,x)).unwrap().to_string())
            .unwrap_or_else(|| "-".to_owned())
    }).collect();
    println!("command\t{name}\t{}\t{}", keys.join(","), answer.join(","));
}
fn main() {
    for call in include_str!("reveal.txt").lines() {
        let source=format!("component App:\n  action go:\n    scrollIntoView({call})\n  view:\n    text \"ok\"\n");
        let file=contract_syntax::parse(&source).unwrap();
        let Stmt::Command{name,args,..}=&file.components[0].actions[0].body[0] else { panic!() };
        save(name,args);
    }
    let mut seed=1243u32;
    for (name, keys) in [
        ("scrollIntoView","block inline behavior row offset"), ("openWindow","reuse"),
        ("reload","ignoreCache"), ("captureScreenshot","clip"),
        ("requestPictureInPicture","presentation title width height"),
        ("showPopover","source"), ("togglePopover","source"), ("saveFile","suggestedName text"),
        ("playSound","at gain group playbackRate pan"), ("sendMIDI","at"),
        ("share","title text url files"), ("stopSounds","group"),
        ("setSounds","group gain playbackRate pan ramp"), ("other","unknown"),
    ] {
        let names: Vec<_> = keys.split_whitespace().collect();
        for case in 0..10 {
            let row=match case {
                0=>vec![], 1=>vec!["-"], 2=>vec!["-","-"], 3=>vec![names[0],"-",names[0]],
                4=>["-","-","-"].into_iter().chain(names.iter().rev().copied()).collect(),
                5=>vec!["⚑","unknown","-"], _=>(0..case).map(|_| {
                    seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    names.get((seed as usize>>8)%(names.len()+2)).copied().unwrap_or("-")
                }).collect()
            };
            let s=Span::default();
            let args:Vec<_>=row.iter().enumerate().map(|(i,&k)|{
                let v=Expr::Number(i as f64,s);
                if k=="-" {v} else {Expr::NamedArg(k.into(),Box::new(v),s)}
            }).collect();
            save(name,&args);
        }
    }
}
