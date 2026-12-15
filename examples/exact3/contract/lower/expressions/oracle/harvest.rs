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
include!("controls.rs");
fn main() {
    controls();
    evaluation_rows();
    enum_bodies();
    statement_fragments();
    templates();
    shapes();
    plans();
    record_read();
    functions();
    statements();
    private_assembly();
    callback_layouts();
    statuses();
    pictures();
    static_cases();
    damaged_constants();
    for data in [vec![], vec![0,1], vec![1], vec![3,4,5], vec![255], vec![2,1,0,0,0,255],
                 vec![6,255,255,255,255], vec![5;66], vec![0,0,0,0,0,0,0,240,127]] {
        let error=exact_plan::Value::from_bytes(&data).unwrap_err();
        println!("malformed\t{}\t{error:?}",hex(&data));
    }
    for call in include_str!("reveal.txt").lines() {
        let source=format!("component App:\n  action go:\n    scrollIntoView({call})\n  view:\n    text \"ok\"\n");
        let file=contract_syntax::parse(&source).unwrap();
        let Stmt::Command{name,args,..}=&file.components[0].actions[0].body[0] else { panic!() };
        save(name,args);
    }
    let span=Span::default();
    let distractors:Vec<_>=["tItle","texT","Title","title","text"].into_iter().enumerate()
        .map(|(i,name)|Expr::NamedArg(name.into(),Box::new(Expr::Number(i as f64,span)),span)).collect();
    save("share",&distractors);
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
            for n in 0..=3 {
                let mut file=contract_syntax::parse("type R = { x: number }\ncomponent App\n  view\n    text \"ok\"\n").unwrap();
                let fields=file.shapes[0].fields.clone();
                file.shapes=["A","M__options","M__apple","M__android","N__apple","M__","M_apple","M__appleX","Z","N__options","M__applf","M_","M__optionsX","M__Options"]
                    .iter().map(|&name|ShapeDecl{name:name.into(),fields:vec![],span:s}).collect();
                file.enums=["M__options","Result"].iter().map(|&name|EnumDecl{name:name.into(),variants:vec![],span:s}).collect();
                file.modules=vec![ModuleDecl{name:"M".into(),declared:"M".into(),package:String::new(),
                    extension:String::new(),kind:if event {ModuleKind::Event} else {ModuleKind::Source},
                    options:if options {fields} else {vec![]},words:["apple","android",""].iter().take(n).map(|&p|
                        PlatformWords{platform:p.into(),package:String::new(),words:vec![]}).collect(),
                    answers:None,args:vec![],raised:String::new(),hold:0,budget:0,handler:None,live:false,
                    request:String::new(),sync:None,data_only:false,imported:false,view_only:false,
                    substitute:String::new(),span:s}];
                let mut trace=vec![];
                Lowerer(&mut trace).declare_shapes(&file).unwrap();
                let all:Vec<_>=file.shapes.iter().map(|a|Ty::Record(a.name.clone()))
                    .chain(file.enums.iter().map(|a|Ty::TaggedEnum(a.name.clone()))).collect();
                let expected:Vec<_>=trace.iter().map(|t|u32::try_from(all.iter().position(|x|x==t).unwrap()).unwrap()).collect();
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
        Expr::Str(s,_) => (1,u32::try_from(plan.strings.iter().position(|t|t==s).unwrap()).unwrap(),0),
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
    rows.extend([tag,u32::try_from(edges.len()).expect("projection exceeds u32"),u32::try_from(kids.len()).expect("projection exceeds u32"),lo,hi]);
    edges.extend(kids);
    u32::try_from(id).expect("projection exceeds u32")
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
        let mut fields=vec![];
        let mut text=String::new();
        let mut spans=vec![];
        for (i,row) in file.routes.as_ref().unwrap().rows.iter().enumerate(){
            for f in &row.fields {
                fields.extend([u32::try_from(i).expect("projection exceeds u32"),u32::try_from(text.len()).expect("projection exceeds u32"),u32::try_from(f.name.len()).expect("projection exceeds u32"),u32::from(contract_types::routes::is_external_pages_call(&f.value,&checked.types.shapes))]);
                text.push_str(&f.name);
                spans.push((row.name.clone(),row.pattern.clone(),f.span));
            }
        }
        let ordinals:Vec<_>=items.iter().map(|it|u32::try_from(spans.iter().position(|(n,p,s)|*s==it.span && n==&it.route_name && p==&it.pattern).unwrap()).unwrap()).collect();
        println!("route\t{text}\t{}\t{}",csv(&fields),csv(&ordinals));
        let mut rows=vec![]; let mut edges=vec![];
        let field=file.routes.as_ref().unwrap().rows[1].fields.iter().find(|f|f.name=="pages").unwrap();
        project_expr(&field.value,&plan,&mut rows,&mut edges);
        emit_tree(&rows,&edges,plan.code(items[0].code));
    }
}
fn hex(bytes:&[u8])->String { bytes.iter().map(|b|format!("{b:02x}")).collect() }
fn static_cases() {
    use exact_plan::Opcode;
    for (t,literal,types) in [
        ("number","42","0,1,0"), ("bool","true","0,1,0"),
        ("string","\"hello\"","0,1,0"), ("string","\"0123456789abcdefg\"","0,1,0"),
        ("number[]","[1,2,3]","2,1,1,0,2,0"),
        ("string[]","[\"one\",\"two\",\"one\"]","2,1,1,0,2,0"),
        ("option<number>","some(3)","1,1,1,0,2,0"),
        ("option<number>","none","1,1,1,0,2,0"),
        ("Foo","Foo(x=4, y=true)","3,1,2,0,3,0,0,3,0"),
    ] {
        let source=format!("type Foo = {{ x: number; y: bool }}\ndata datum: {t} = {literal}\nassert datum === datum\ncomponent App:\n  view:\n    text \"ok\"\n");
        let file=contract_syntax::parse(&source).unwrap_or_else(|e|panic!("{literal} {e:?}"));
        let checked=contract_types::check(&file,contract_lower::tags::style).unwrap_or_else(|e|panic!("{literal} {e:?}"));
        let bytes=&checked.types.shapes.static_data["datum"].1;
        let (plan,items)=contract_lower::compile_assert_plan(&checked).unwrap().unwrap();
        assert_eq!(plan.derives.len(),1);
        assert_eq!(plan.str(plan.derives[0].name),"@data_datum");
        assert_eq!(plan.code(items[0].lhs),plan.code(items[0].rhs.unwrap()));
        assert_eq!(plan.code(items[0].lhs)[0],Opcode::LoadDerive as u8);
        let mut r=exact_plan::bytes::Reader::new(plan.code(plan.derives[0].body));
        let mut ops=Vec::<u64>::new();
        let mut text=Vec::<u8>::new();
        while !r.is_empty() {
            let op=Opcode::from_wire(r.u8().unwrap()).unwrap();
            let arg=match op {
                Opcode::Return=>break,
                Opcode::Number=>r.f64().unwrap().to_bits(),
                Opcode::Bool=>r.u8().unwrap() as u64,
                Opcode::Str=>{
                    let s=plan.str(exact_plan::StrId(r.u32().unwrap()));
                    let off=u64::from(u32::try_from(text.len()).unwrap());
                    text.extend(s.as_bytes());
                    (u64::from(u32::try_from(s.len()).unwrap())<<32)|off
                }
                Opcode::List=>r.u32().unwrap() as u64,
                Opcode::Record=>{
                    let _=r.u32().unwrap();
                    ops.splice(0..0,[61,0]);
                    0
                }
                Opcode::Some|Opcode::None|Opcode::Unit=>0,
                _=>panic!("{op:?}"),
            };
            ops.extend([op as u64,arg]);
        }
        println!("constant\t{}\t{}\t{}\t{}",hex(bytes),types,hex(&ops.into_iter().flat_map(u64::to_le_bytes).collect::<Vec<_>>()),hex(&text));
    }
}

fn statements() {
    let source="component App:\n  state count = 0\n  action bump:\n    count = 7\n  view:\n    text \"ok\"\n";
    let file=contract_syntax::parse(source).unwrap();
    let checked=contract_types::check(&file,contract_lower::tags::style).unwrap();
    let analysis=contract_analyze::check(&checked).unwrap();
    let p=contract_lower::lower(&checked,&analysis,None).unwrap();
    emit_tree(&[0,0,0,0,(7f64.to_bits()>>32) as u32,33,0,1,0,0],&[0],p.code(p.actions[0].body));
}
// These rows describe the source arguments, not the instructions that implement
// callbacks, sort temporaries, function frames, or block cleanup.
fn functions() {
    for (expr,tag,direction) in [
        ("[3,1].map(x => x)",30,0),
        ("[3,1].filter(x => x > 1)",31,0),
        ("sortBy([3,1], x => x)",43,0),
        ("sortBy([3,1], x => x, \"desc\")",43,1),
        ("add(3,1)",29,0),
    ] {
        let source=format!("fn add(a: number, b: number) -> number = a + b\nassert {expr} === {expr}\ncomponent App:\n  view:\n    text \"ok\"\n");
        let file=contract_syntax::parse(&source).unwrap_or_else(|e|panic!("{expr} {e:?}"));
        let checked=contract_types::check(&file,contract_lower::tags::style).unwrap_or_else(|e|panic!("{expr} {e:?}"));
        let (plan,items)=contract_lower::compile_assert_plan(&checked).unwrap().unwrap();
        let mut rows=vec![0,0,0,0,0x40080000, 0,0,0,0,0x3ff00000];
        let mut edges=vec![0,1];
        if tag==29 {
            rows.extend([7,0,0,0,10, 7,0,0,1,10, 13,2,2,0,0, 29,4,3,0,0]);
            edges.extend([2,3,0,1,4]);
        } else {
            rows.extend([5,0,2,0,0, 7,0,0,u32::from(tag==43),10]);
            if tag==31 {
                rows.extend([13,2,2,9,0, 31,4,2,1,0]);
                edges.extend([3,1,2,4]);
            } else {
                rows.extend([tag,2,2,1,direction]);
                edges.extend([2,3]);
            }
        }
        emit_tree(&rows,&edges,plan.code(items[0].lhs));
    }

    let file=contract_syntax::parse("component App:\n  state count = 0\n  action bump:\n    let n = 7\n    count = n\n  view:\n    text \"ok\"\n").unwrap();
    let checked=contract_types::check(&file,contract_lower::tags::style).unwrap();
    let analysis=contract_analyze::check(&checked).unwrap();
    let p=contract_lower::lower(&checked,&analysis,None).unwrap();
    emit_tree(&[0,0,0,0,0x401c0000, 32,0,1,0,0, 7,0,0,0,10, 33,1,1,0,0, 42,2,2,0,0],
        &[0,2,1,3],p.code(p.actions[0].body));
}

// Exercise private checked-scope inputs directly against the Plan assembler.
fn private_assembly() {
    use exact_plan::{asm::Asm, DerivesId, Opcode, Stdlib, StrId};
    let mut a=Asm::new();
    a.load_item(65535);
    emit_tree(&[7,0,0,65535,7],&[],&a.finish());
    let mut a=Asm::new();
    a.str(StrId(14));
    emit_tree(&[1,0,0,14,0,27,0,1,2,0],&[0],&a.finish());
    let mut a=Asm::new();
    a.load_derive(DerivesId(92));
    emit_tree(&[7,0,0,92,1],&[],&a.finish());
    let mut a=Asm::new();
    a.number(5.).bind_local().load_local(0).drop_local();
    emit_tree(&[0,0,0,0,0x40140000,7,0,0,0,10,22,0,2,0,0],&[0,1],&a.finish());
    let mut a=Asm::new();
    a.number(5.).call(Stdlib::ToString).str(StrId(12)).simple(Opcode::Eq);
    emit_tree(&[0,0,0,0,0x40140000,1,0,0,12,0,13,0,2,5,2],&[0,1],&a.finish());
    let mut a=Asm::new();
    a.str(StrId(12)).number(5.).call(Stdlib::ToString).simple(Opcode::Ne);
    emit_tree(&[1,0,0,12,0,0,0,0,0,0x40140000,13,0,2,6,4],&[0,1],&a.finish());
    let mut a=Asm::new();
    let end=a.label();
    let next=a.label();
    a.str(StrId(2)).bind_local().load_local(0).str(StrId(3)).simple(Opcode::Eq)
        .jump_if_false(next).bool(true).jump(end).place(next).bool(false).place(end).drop_local();
    emit_tree(&[1,0,0,2,0, 7,0,0,0,10, 1,0,0,3,0, 13,0,2,5,0, 3,0,0,1,0, 3,0,0,0,0, 18,2,4,1,0],
        &[1,2,0,3,4,5],&a.finish());
}

fn statuses() {
    use exact_plan::{asm::{Asm,Arg},Opcode::*,ResourcesId};
    for (name,kind,op) in [
        ("failed",1,FailedResource),("failure",1,FailureResource),
        ("failed",2,FailedMutation),("failure",2,FailureMutation),
        ("current",1,CurrentResource),("pending",1,PendingResource),("pending",2,PendingMutation),
        ("hasMore",1,HasMoreResource),("capped",1,CappedResource),
        ("pendingMore",1,PendingMoreResource),("failedMore",1,FailedMoreResource),
        ("failureMore",1,FailureMoreResource)
    ] {
        let mut a=Asm::new();
        a.op(op,&[Arg::Idx(8)]);
        let ret=if matches!(op,FailureResource|FailureMutation|FailureMoreResource){2}else{1};
        println!("status\t{name}\t{kind}\t{ret}\t{}",op as u8);
        emit_tree(&[44,0,0,8,op as u32],&[],&a.finish());
    }
    for (tag,op) in [(36,Refresh),(37,MoreResource),(38,RetryResource)] {
        let mut a=Asm::new();
        a.op(op,&[Arg::Idx(7)]);
        emit_tree(&[tag,0,0,7,1],&[],&a.finish());
    }
    let mut a=Asm::new();
    let done=a.label();
    a.failed_resource(ResourcesId(7)).jump_if_false(done).refresh(ResourcesId(7)).jump(done).place(done);
    emit_tree(&[38,0,0,7,0],&[],&a.finish());
}

fn pictures() {
    for (id,want) in [("card","card"),("card","other"),("two","TWО"),("pic","pic2")] {
        let source=format!("component App:\n  action sendPic:\n    share(files=[\"#{want}\"])\n  view:\n    column id=\"{id}\"\n      text \"ok\"\n");
        let file=contract_syntax::parse(&source).unwrap();
        let checked=contract_types::check(&file,contract_lower::tags::style).unwrap();
        let analysis=contract_analyze::check(&checked).unwrap();
        let result=match contract_lower::lower(&checked,&analysis,None) {
            Ok(_)=>0,
            Err(err)=>{assert_eq!(err.id,"lower-share-picture","{err:?}"); 1}
        };
        println!("picture\t{id}\t{want}\t{result}");
    }
}

// Hand-built checked inputs exercise failures hidden by front-end validation.
fn damaged_constants(){
    for (t,literal,bad,kind,who,reason) in [
        ("number","1",&[255][..],1,"datum","UnknownValueTag(255)"),
        ("number","1",&[6,0,0,0,0],3,"number",""),
        ("Foo","Foo(x=1)",&[7,0,0,0,0],4,"Foo",""),
    ] {
        let source=format!("type Foo = {{ x: number }}\ndata datum: {t} = {literal}\nassert datum === datum\ncomponent App:\n  view:\n    text \"ok\"\n");
        let file=contract_syntax::parse(&source).unwrap();
        let mut checked=contract_types::check(&file,contract_lower::tags::style).unwrap();
        checked.types.shapes.static_data.get_mut("datum").unwrap().1=bad.into();
        let errors=contract_lower::compile_assert_plan(&checked).err().unwrap();
        assert_eq!(errors.len(),1);
        let e=&errors[0];
        assert_eq!(e.id,if kind==4 {"lower-data-shape"} else {"lower-data-value"});
        println!("data_message\t{kind}\t{who}\t{reason}\t{}",e.message);
    }
}

fn record_read(){
    for prefix in ["","type Unused = { z: string }\n"] {
    let file=contract_syntax::parse(&[prefix,"type Pair = { x: number; y: number }\nassert Pair(y=2, x=1).y === 2\ncomponent App:\n  view:\n    text \"ok\"\n"].concat()).unwrap();
    let checked=contract_types::check(&file,contract_lower::tags::style).unwrap();
    let (plan,items)=contract_lower::compile_assert_plan(&checked).unwrap().unwrap();
    assert_eq!(plan.compiler_identity,contract_lower::compiler_identity());
    if !prefix.is_empty() {assert!(plan.strings.iter().any(|s|s=="z"));}
    let bytes=plan.code(items[0].lhs);
    assert_eq!(bytes[18],exact_plan::Opcode::Record as u8);
    let ty=u32::from_le_bytes(bytes[19..23].try_into().unwrap());
    emit_tree(&[0,0,0,0,0x3ff00000,0,0,0,0,0x40000000,17,0,2,ty,0,8,2,1,1,0],&[0,1,2],bytes);
    }
}

fn evaluation_rows(){
    for lines in ["","assert true\n","assert 1 === 2\n","assert 1 === 2\nassert true\nassert 3 === 4\n"] {
        let source=format!("{lines}component App:\n  view:\n    text \"ok\"\n");
        let file=contract_syntax::parse(&source).unwrap();
        let checked=contract_types::check(&file,contract_lower::tags::style).unwrap();
        let rows=file.asserts();
        let flags:Vec<_>=rows.iter().map(|r|u32::from(r.rhs.is_some())).collect();
        let mut observed=vec![];
        let result=contract_lower::compile_assert_plan(&checked).unwrap();
        if let Some((_,items))=result {
            for item in items {
                let index=rows.iter().position(|r|r.span==item.span).unwrap();
                observed.extend([u32::try_from(index).expect("projection exceeds u32"),u32::from(item.rhs.is_some())]);
            }
        }else{assert!(rows.is_empty())}
        println!("evaluation\t{}\t{}\t{}",csv(&flags),observed.len()/2,csv(&observed));
    }
}

fn enum_bodies(){
    for (which,expr) in ["Choice.One(7)","Choice.Empty","match Choice.One(7) { case One(saved) => saved, case Empty => 0 }"].iter().enumerate(){
        let source=format!("enum Choice = One(value: number) | Empty\nassert {expr} === {expr}\ncomponent App:\n  view:\n    text \"ok\"\n");
        let file=contract_syntax::parse(&source).unwrap_or_else(|e|panic!("{expr} {e:?}"));
        let checked=contract_types::check(&file,contract_lower::tags::style).unwrap_or_else(|e|panic!("{expr} {e:?}"));
        let (plan,items)=contract_lower::compile_assert_plan(&checked).unwrap().unwrap();
        let code=plan.code(items[0].lhs);
        let tag=plan.strings.iter().position(|s|s==if which==1 {"Empty"}else{"One"}).unwrap();
        let ty=u32::from_le_bytes(code[15..19].try_into().unwrap());
        println!("enum_case\t{which}\t{tag}\t{ty}\t{}",hex(code));
    }
}

fn statement_fragments(){
    use exact_plan::{asm::Asm,Opcode,SlotsId,ResourcesId,MutationsId,StrId};
    for (kind,a,b,n) in [(33,11,0,0),(34,42,0,0),(34,12,0,65535),(35,87,19,3),
                         (36,7,0,0),(37,7,1,0),(38,7,0,0),(38,7,1,0)]{
        let mut asm=Asm::new();
        asm.number(23.5);
        let base=asm.position();
        match kind {
            33=>{asm.store_slot(SlotsId(a));}
            34=>{asm.command(StrId(a),n);}
            35=>{asm.send(MutationsId(a),StrId(b),n);}
            36=>{asm.refresh(ResourcesId(a));}
            37=>{asm.op(Opcode::MoreResource,&[exact_plan::asm::Arg::Idx(a)]);}
            38 if b==0=>{
                let done=asm.label();
                asm.failed_resource(ResourcesId(a)).jump_if_false(done).refresh(ResourcesId(a)).jump(done).place(done);
            }
            38=>{asm.op(Opcode::RetryResource,&[exact_plan::asm::Arg::Idx(a)]);}
            _=>unreachable!()
        }
        let bytes=asm.finish();
        println!("fragment\t{kind}\t{a}\t{b}\t{n}\t{base}\t{}",hex(&bytes[base as usize..bytes.len()-1]));
    }
}

fn templates(){
    for expr in ["`x=${42}`","`é${0.0000001} // ${42}`","`s=${\"a\"}.`","`v=${1.25}`"] {
        let source=format!("assert {expr} === {expr}\ncomponent App:\n  view:\n    text \"ok\"\n");
        let file=contract_syntax::parse(&source).unwrap_or_else(|e|panic!("{expr} {e:?}"));
        let checked=contract_types::check(&file,contract_lower::tags::style).unwrap();
        let (plan,items)=contract_lower::compile_assert_plan(&checked).unwrap().unwrap();
        let Expr::Template(parts,_)=&file.asserts()[0].lhs else {panic!("{expr}")};
        let mut rows=vec![];
        let mut text=vec![];
        for part in parts {
            use contract_syntax::TemplatePart;
            match part {
                TemplatePart::Text(s)|TemplatePart::Expr(Expr::Str(s,_))=>{
                    rows.extend([u32::from(matches!(part,TemplatePart::Expr(_))),u32::try_from(text.len()).expect("projection exceeds u32"),u32::try_from(s.len()).expect("projection exceeds u32")]);
                    text.extend_from_slice(s.as_bytes());
                }
                TemplatePart::Expr(Expr::Number(n,_))=>rows.extend([2,n.to_bits() as u32,(n.to_bits()>>32) as u32]),
                _=>panic!("{part:?}"),
            }
        }
        let code=plan.code(items[0].lhs);
        assert_eq!(code.len(),6,"{expr} {code:?}");
        let id=exact_plan::StrId(u32::from_le_bytes(code[1..5].try_into().unwrap()));
        println!("template\t{}\t{}\t{}",csv(&rows),hex(&text),hex(plan.str(id).as_bytes()));
    }
}

// Reference byte fragments on both sides of a callback body. The surrounding
// Plan assembler owns the branch target because it knows the final PC.
fn callback_layouts() {
    use exact_plan::{asm::Asm, Opcode, Stdlib};
    for (tag,op,direction,extra) in [(30,Opcode::Map,0,0u16),(31,Opcode::Filter,0,0),
                                    (43,Opcode::Map,0,1),(43,Opcode::Map,1,1)] {
        for (base,argc) in [(0u16,0),(7,1),(65533-extra,2)] {
            let mut prefix=Asm::new();
            let mut suffix=Asm::new();
            if tag==43 {
                prefix.bind_local().load_local(base).load_local(base);
                suffix.bool(direction!=0).call(Stdlib::SortBy).drop_local();
            }
            let mut before=prefix.finish();
            let mut after=suffix.finish();
            assert_eq!(before.pop(),Some(Opcode::Return as u8));
            assert_eq!(after.pop(),Some(Opcode::Return as u8));
            let split=before.len();
            before.extend(after);
            println!("callback\t{tag}\t{base}\t{argc}\t{direction}\t{}\t{}\t{}\t{split}\t0x{}",op as u8,base+extra,base+extra+2,hex(&before));
        }
    }
}
