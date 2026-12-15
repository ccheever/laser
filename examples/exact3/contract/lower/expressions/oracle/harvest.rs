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
    plans();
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

fn project_expr(e:&Expr,plan:&exact_plan::Plan,rows:&mut Vec<u32>,edges:&mut Vec<u32>)->u32 {
    let mut kids=Vec::new();
    let mut push=|child:&Expr|kids.push(project_expr(child,plan,rows,edges));
    let (tag,lo,hi)=match e {
        Expr::Number(x,_) => (0,x.to_bits() as u32,(x.to_bits()>>32) as u32),
        Expr::Str(s,_) => (1,plan.strings.iter().position(|t|t==s).unwrap() as u32,0),
        Expr::Bool(x,_) => (3,u32::from(*x),0),
        Expr::None(_) => (4,0,0),
        Expr::List(items,_) => { for x in items {push(x)} (5,0,0) }
        Expr::Some(x,_) => {push(x); (6,0,0)}
        Expr::Unary(op,x,_) => {push(x); (12,*op as u32,0)}
        Expr::Binary(op,a,b,_) => {push(a);push(b); (13,*op as u32,u32::from(matches!(**a,Expr::Str(..))))}
        Expr::Ternary(a,b,c,_) => {push(a);push(b);push(c);(14,0,0)}
        other => panic!("unprojected {other:?}")
    };
    let id=rows.len()/5;
    rows.extend([tag,edges.len() as u32,kids.len() as u32,lo,hi]);
    edges.extend(kids);
    id as u32
}
fn emit_tree(rows:&[u32], edges:&[u32], answer:&[u8]) {
    println!("tree\t{}\t{}\t{}",csv(rows),csv(edges),answer.iter().map(|b|format!("{b:02x}")).collect::<String>());
}
fn plans(){
    for input in ["42","-1","true","false","!false","1 + 2 * 3","1 - 3","4 / 2","7 % 3",
        "2 == 3","3 != 5","2 < 4","2 <= 4","5 > 2","5 >= 3","true && false","false || true",
        "true ? 1 : 2","false ? (true ? 3 : 4) : 5","true && (false || true)",
        "[1, 2, 3]","\"a\" + \"b\"","some(3)","\"hello\""] {
        let source=format!("assert {input} === {input}\ncomponent App:\n  view:\n    text \"ok\"\n");
        let file=contract_syntax::parse(&source).unwrap_or_else(|e|panic!("{input} {e:?}"));
        let checked=contract_types::check(&file,contract_lower::tags::style).unwrap_or_else(|e|panic!("{input} {e:?}"));
        let (plan,items)=contract_lower::compile_assert_plan(&checked).unwrap().unwrap();
        let mut rows=vec![]; let mut edges=vec![];
        project_expr(&file.asserts()[0].lhs,&plan,&mut rows,&mut edges);
        emit_tree(&rows,&edges,plan.code(items[0].lhs));
    }
    for pages in ["[]","[\"intro\", \"guide\"]"] {
        let source=format!("routes nav:\n  home \"/\" render=build\n  article \"/articles/:slug\" render=build pages={pages}\ncomponent App:\n  view:\n    text(top(nav).url)\n");
        let file=contract_syntax::parse(&source).unwrap();
        let checked=contract_types::check(&file,contract_lower::tags::style).unwrap();
        let (plan,items)=contract_lower::compile_route_pages_plan(&checked).unwrap().unwrap();
        let mut rows=vec![]; let mut edges=vec![];
        let field=file.routes.as_ref().unwrap().rows[1].fields.iter().find(|f|f.name=="pages").unwrap();
        project_expr(&field.value,&plan,&mut rows,&mut edges);
        emit_tree(&rows,&edges,plan.code(items[0].code));
    }
}
