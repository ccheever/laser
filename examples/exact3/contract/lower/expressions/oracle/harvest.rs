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
    shapes();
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

// Capture the private reference's ty_id calls at its module boundary.
use contract_types::Ty;
use contract_syntax::{ModuleDecl, ModuleKind, PlatformWords, ShapeDecl, EnumDecl};
use contract_lower::LowerError;
struct Lowerer<'a>(&'a mut Vec<Ty>);
impl Lowerer<'_> {
    fn ty_id(&mut self, ty:&Ty)->Result<(),LowerError> {
        self.0.push(ty.clone());
        Ok(())
    }
}
mod shapes { include!("shape_types.rs"); }
mod projection { include!("projection.rs"); }
fn csv(v:&[u32])->String {v.iter().map(u32::to_string).collect::<Vec<_>>().join(",")}
fn shapes() {
    let s=Span::default();
    for event in [false,true] {
        for options in [false,true] {
            for n in 0..=2 {
                let mut file=contract_syntax::parse("type R = { x: number }\ncomponent App\n  view\n    text \"ok\"\n").unwrap();
                let fields=file.shapes[0].fields.clone();
                file.shapes=["A","M__options","M__apple","M__android","N__apple","M__","M_apple","M__appleX","Z"]
                    .iter().map(|&name|ShapeDecl{name:name.into(),fields:vec![],span:s}).collect();
                file.enums=["M__options","Result"].iter().map(|&name|EnumDecl{name:name.into(),variants:vec![],span:s}).collect();
                file.modules=vec![ModuleDecl{name:"M".into(),declared:"M".into(),package:String::new(),
                    extension:String::new(),kind:if event {ModuleKind::Event} else {ModuleKind::Source},
                    options:if options {fields} else {vec![]},words:["apple","android"].iter().take(n).map(|&p|
                        PlatformWords{platform:p.into(),package:String::new(),words:vec![]}).collect(),
                    answers:None,args:vec![],raised:String::new(),hold:0,budget:0,handler:None,live:false,
                    request:String::new(),sync:None,data_only:false,imported:false,view_only:false,
                    substitute:String::new(),span:s}];
                let mut trace=vec![];
                Lowerer(&mut trace).declare_shapes(&file).unwrap();
                let all:Vec<_>=file.shapes.iter().map(|a|Ty::Record(a.name.clone()))
                    .chain(file.enums.iter().map(|a|Ty::TaggedEnum(a.name.clone()))).collect();
                let expected:Vec<_>=trace.iter().map(|t|all.iter().position(|x|x==t).unwrap() as u32).collect();
                let (text,rows,mods,words)=projection::project(&file);
                println!("shape\t{}\t{}\t{}\t{}\t{}\t{}",String::from_utf8(text).unwrap(),csv(&rows),csv(&mods),csv(&words),file.enums.len(),csv(&expected));
            }
        }
    }
}
