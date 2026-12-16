#![allow(dead_code, unexpected_cfgs)]
use exact_core_eval::{self as ce, Scope, Trap};
use exact_plan::{Plan, SlotsId, Stdlib, Value};
use std::{fs::OpenOptions, io::Write};
use ce::routes;
include!("route.rs");
mod expressions;
mod format_locales;
mod html;
mod lists;
mod record;
mod strings;
mod untrusted;

fn word(out: &mut Vec<u8>, n: usize) {
    out.extend(u32::try_from(n).expect("wire length").to_le_bytes())
}
fn vecrow(
    group: &str,
    op: usize,
    x: u64,
    y: u64,
    z: u64,
    a: &[u8],
    b: &[u8],
    c: &[u8],
    want: &[u8],
) {
    let mut row = vec![];
    word(&mut row, op);
    for n in [x, y, z] {
        row.extend(n.to_le_bytes())
    }
    for s in [a, b, c, want] {
        word(&mut row, s.len())
    }
    for s in [a, b, c, want] {
        row.extend(s)
    }
    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(format!("vectors/{group}.bin"))
        .unwrap();
    f.write_all(&row).unwrap();
}
fn enc(v: &Value, out: &mut Vec<u8>) {
    enc_mode(v, out, false)
}
fn enc_mode(v: &Value, out: &mut Vec<u8>, result: bool) {
    match v {
        Value::Number(x) => {
            out.push(0);
            out.extend(if result && x.is_nan() { 0x7ff8000000000000 } else { x.to_bits() }.to_le_bytes())
        }
        Value::Bool(x) => out.extend([1, *x as u8]),
        Value::Unit => out.push(4),
        Value::Option(None) => out.push(3),
        Value::Option(Some(x)) => {
            out.push(5);
            enc_mode(x, out, result)
        }
        Value::List(xs) | Value::Record(xs) => {
            out.push(if matches!(v, Value::List(_)) { 14 } else { 13 });
            word(out, xs.len());
            for x in xs.iter() {
                enc_mode(x, out, result)
            }
        }
        _ => {
            let s = v.as_str().unwrap();
            out.push(2);
            word(out, s.len());
            out.extend(s.as_bytes())
        }
    }
}
fn val(v: &Value) -> Vec<u8> {
    let mut out = vec![];
    enc(v, &mut out);
    out
}
fn seq(xs: &[Value]) -> Vec<u8> {
    val(&Value::list(xs.to_vec()))
}
mod strings_observer {
    use super::*;
    use ce::strings as s;
    pub use s::TooLong;
    pub use std::cmp::Ordering;
    pub fn order(a: &str, b: &str) -> std::cmp::Ordering {
        let r = s::order(a, b);
        vecrow(
            "text",
            0,
            0,
            0,
            0,
            a.as_bytes(),
            b.as_bytes(),
            &[],
            &[r as u8],
        );
        r
    }
    pub fn index_of(a: &str, b: &str) -> f64 {
        let r = s::index_of(a, b);
        vecrow(
            "text",
            1,
            0,
            0,
            0,
            a.as_bytes(),
            b.as_bytes(),
            &[],
            &(r as i64).to_le_bytes(),
        );
        r
    }
    pub fn split(a: &str, b: &str) -> Vec<String> {
        let r = s::split(a, b);
        let mut out = vec![];
        for p in &r {
            word(&mut out, p.len());
            out.extend(p.as_bytes())
        }
        vecrow("text", 2, 0, 0, 0, a.as_bytes(), b.as_bytes(), &[], &out);
        r
    }
    pub fn pieces(a: &str, b: &str) -> usize {
        let r = s::pieces(a, b);
        vecrow(
            "text",
            3,
            0,
            0,
            0,
            a.as_bytes(),
            b.as_bytes(),
            &[],
            &u32::try_from(r).expect("piece count").to_le_bytes(),
        );
        r
    }
    pub fn slice(a: &str, x: f64, y: f64) -> String {
        let r = s::slice(a, x, y);
        vecrow(
            "text",
            4,
            x.to_bits(),
            y.to_bits(),
            0,
            a.as_bytes(),
            &[],
            &[],
            r.as_bytes(),
        );
        r
    }
    pub fn replace_all(a: &str, b: &str, c: &str, l: usize) -> Result<String, TooLong> {
        let r = s::replace_all(a, b, c, l);
        vecrow(
            if a.len() > 1000 { "quadratic" } else { "text" },
            5,
            l as u64,
            0,
            r.is_err() as u64,
            a.as_bytes(),
            b.as_bytes(),
            c.as_bytes(),
            r.as_deref().unwrap_or("").as_bytes(),
        );
        r
    }
    pub fn escape_html(a: &str, l: usize) -> Result<Option<String>, TooLong> {
        let r = html::escape_html(a, l).map_err(|_| TooLong);
        let status = match r {
            Err(_) => 1,
            Ok(None) => 2,
            _ => 0,
        };
        vecrow(
            "text",
            6,
            l as u64,
            0,
            status,
            a.as_bytes(),
            &[],
            &[],
            r.as_ref()
                .ok()
                .and_then(|s| s.as_deref())
                .unwrap_or("")
                .as_bytes(),
        );
        r
    }
}
fn rem_f64(a: f64, b: f64) -> f64 {
    let n = a % b;
    vecrow(
        "rem",
        7,
        a.to_bits(),
        b.to_bits(),
        0,
        &[],
        &[],
        &[],
        &n.to_bits().to_le_bytes(),
    );
    n
}
fn untyped(v: &Value, out: &mut String) {
    let old = out.clone();
    ce::untyped(v, out);
    vecrow(
        "record",
        8,
        0,
        0,
        0,
        &val(v),
        old.as_bytes(),
        &[],
        out.as_bytes(),
    )
}
mod native_props {
    use super::*;
    pub fn serialize(xs: &[Value]) -> Option<String> {
        let r = ce::native_props::serialize(xs);
        vecrow(
            "record",
            9,
            0,
            0,
            r.is_none() as u64,
            &seq(xs),
            &[],
            &[],
            r.as_deref().unwrap_or("").as_bytes(),
        );
        r
    }
}
mod lists_observer {
    use super::*;
    use ce::lists as l;
    pub use exact_plan::Value;
    pub fn sort_by(xs: &[Value], ks: &[Value], desc: bool) -> Option<Vec<Value>> {
        let r = l::sort_by(xs, ks, desc);
        vecrow(
            "lists",
            10,
            desc as u64,
            0,
            r.is_none() as u64,
            &seq(xs),
            &seq(ks),
            &[],
            &r.as_deref().map(seq).unwrap_or_default(),
        );
        r
    }
    pub fn slice(xs: &[Value], a: f64, b: f64) -> &[Value] {
        let r = l::slice(xs, a, b);
        vecrow(
            "lists",
            11,
            a.to_bits(),
            b.to_bits(),
            0,
            &seq(xs),
            &[],
            &[],
            &seq(r),
        );
        r
    }
    pub fn concat(xs: &[Value], ys: &[Value]) -> Vec<Value> {
        let r = l::concat(xs, ys);
        vecrow("lists", 12, 0, 0, 0, &seq(xs), &seq(ys), &[], &seq(&r));
        r
    }
    fn find(xs: &[Value], x: &Value, strict: bool) -> Option<usize> {
        let r = if strict {
            l::index_of(xs, x)
        } else {
            l::position(xs, x)
        };
        vecrow(
            "lists",
            13,
            strict as u64,
            0,
            0,
            &seq(xs),
            &val(x),
            &[],
            &(r.map_or(u32::MAX,|n|u32::try_from(n).unwrap())).to_le_bytes(),
        );
        r
    }
    pub fn position(xs: &[Value], x: &Value) -> Option<usize> {
        find(xs, x, false)
    }
    pub fn index_of(xs: &[Value], x: &Value) -> Option<usize> {
        find(xs, x, true)
    }
}
fn formatting(f: Stdlib, args: &[Value], plan: &Plan) -> Option<Value> {
    let result = ce::formatting(f, args, plan);
    let locale = args.last().unwrap().as_str().unwrap();
    let tag = locale.split(' ').next().unwrap();
    let data = plan.format_data(locale).map(|x| x.0).unwrap_or("");
    let group = if data.is_empty() && !tag.is_empty(){String::from("fmt-missing")}else{format!("fmt-{tag}")};
    let file = format!("vectors/{group}.data");
    if !std::path::Path::new(&file).exists() {
        std::fs::write(file, data).unwrap()
    }
    vecrow(
        &group,
        14,
        f as u64,
        0,
        result.is_none() as u64,
        &seq(args),
        &[],
        &[],
        result
            .as_ref()
            .and_then(Value::as_str)
            .unwrap_or("")
            .as_bytes(),
    );
    result
}
struct Snap {
    routes: Option<routes::Routes>,
    events: Vec<u8>,
    extra: Vec<Value>,
    n: usize,
    reads: usize,
}
impl Scope for Snap {
    fn routes(&self)->Option<&routes::Routes>{self.routes.as_ref()}
    fn refuse(&mut self,_:&str,message:&str){self.events.push(165);enc(&Value::str(message),&mut self.events)}
    fn note_route_reset(&mut self){self.events.push(166)}
    fn executable(&self, _: u32) -> Option<std::rc::Rc<[ce::Step]>> {
        None
    }
    fn cut(&self, r: Option<u32>) -> Option<u16> {
        r.is_none().then_some(0)
    }
    fn slot(&mut self, id: SlotsId, _: usize) -> Result<Value, Trap> {
        if !self.extra.is_empty(){
            if id.0==1{self.reads+=1;}
            return Ok(self.extra[id.0 as usize].clone())
        }
        if self.n == 0 {
            return Ok(Value::Unit);
        }
        if id.0 == 0 {
            return Ok(Value::list(
                (0..self.n).map(|i| Value::Number(i as f64)).collect(),
            ));
        }
        self.reads += 1;
        Ok(Value::Number(0.))
    }
    fn derive(&mut self, _: u32, _: usize) -> Result<Value, Trap> {
        Ok(Value::Unit)
    }
    fn store(&mut self, _: SlotsId, _: Value, _: usize) -> Result<(), Trap> {
        Ok(())
    }
}
fn observe_wire(p: &Plan, wire: &[u8], n: usize) {
    observe_program(p,wire,n,vec![]);
}
fn observe_program(p:&Plan,wire:&[u8],n:usize,extra:Vec<Value>){
    let routes=if p.router.is_some() && !extra.is_empty(){Some(routes::Routes::new(p).unwrap())}else{None};
    let mut snap = Snap { n, reads: 0,extra,routes,events:vec![] };
    let mut lens = vec![];
    for l in [
        p.strings.len(),
        p.slots.len(),
        p.derives.len(),
        p.types.len(),
        p.resources.len(),
        p.mutations.len(),
    ] {
        word(&mut lens, l)
    }
    for ty in &p.types{word(&mut lens,ty.fields.len as usize)}
    if let Some(r)=&snap.routes{lens.extend(table_bytes(r))}
    let linked=ce::linked_body(wire);
    let bad=linked.is_err();
    vecrow("link",21,0,0,bad as u64,wire,&[],&[],linked.unwrap_or_else(|e|e).as_bytes());
    let slots=seq(&[Value::list((0..n).map(|i|Value::Number(i as f64)).collect()),Value::Number(0.)]);
    let group=if snap.routes.is_some(){"routes"}else if snap.extra.is_empty(){"wire"}else{"calls"};
    let slots=if snap.extra.is_empty(){slots}else{seq(&snap.extra)};
    for _ in 0..if n == 0 { 1 } else { 2 } {
        let initial=snap.reads;
        let mut want = vec![];
        match ce::lower(wire) {
            Err(e) => {
                want.push(1);
                want.extend(e.as_bytes())
            }
            Ok(steps) => match ce::run(&steps, p, &mut snap) {
                Ok(v) => {
                    want.push(0);
                    enc_mode(&v, &mut want, true)
                }
                Err(t) => {
                    want.push(2);
                    want.extend(format!("{t:?}").as_bytes())
                }
            },
        }
        snap.events.extend(want);
        let want=std::mem::take(&mut snap.events);
        vecrow(
            group,
            15,
            n as u64,
            snap.reads as u64,
            initial as u64,
            wire,
            &lens,
            &slots,
            &want,
        );
    }
}
fn main() {
    let mut nested=Value::str("海");
    for i in 0..66{
        let mut size=ce::ValueSize::container();
        let (code,n,b)=match size.add_value(&nested,0){
            Ok(())=>{let (n,b)=size.remaining();(0,n,b as u64)}
            Err(Trap::ValueTooDeep{..})=>(13,0,0),
            e=>panic!("{e:?}")
        };
        vecrow("bounds",22,n,b,code,&val(&nested),&[],&[],&[]);
        nested=if i%2==0{Value::some(nested)}else{Value::list(vec![nested,Value::Unit])};
    }

    strings::harvest();
    lists::harvest();
    more_lists();
    expressions::harvest();
    record::harvest();
    let s=Value::str;
    for schema in [r#"{"r":[["x",null],["y",{"l":null}]]}"#,r#"{"r":[["\ud83d\ude00",true]]}"#, r#"{"r":[["\ud83d",true]]}"#, r#"{"r":0.1e-}"#, "bad",r#"{"r":[],"r":[["a",1]]}"#]{
        let key=Value::list(vec![s("row"),s(schema)]);
        let value=Value::record(vec![Value::Number(3.5),Value::list(vec![s("海"), Value::NONE])]);
        native_props::serialize(&[key,value]);
    }
    for xs in [vec![s("key")],vec![s("b"),Value::Bool(true),s("hide"),Value::NONE],vec![s("x"),Value::Number(f64::INFINITY)]]{
        native_props::serialize(&xs);
        untyped(&Value::list(xs), &mut String::new());
    }
    format_locales::harvest();
    untrusted::harvest();
    more_calls();
    more_routes();
    diagnostics();
    more_diagnostics();
    wide_diagnostics();
    marks();
    debug_forms();
    shared_rows::harvest();
    let mut seed = 41u64;
    for i in 0..48 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let s = format!("😀{seed}x峰");
        strings_observer::order(&s, "\u{e000}");
        let _ = strings_observer::replace_all(&s, "", "-", i);
        strings_observer::slice(&s, i as f64 - 24., f64::INFINITY);
        rem_f64(f64::from_bits(seed), f64::from_bits(seed.rotate_left(29)));
        let bits = match i {
            0 => 0,
            1 => 1,
            2 => f64::MAX.to_bits(),
            3 => f64::NEG_INFINITY.to_bits(),
            4 => 1469358899709795.25f64.to_bits(),
            _ => seed,
        };
        let x = f64::from_bits(bits);
        let args = [Value::Number(x), Value::Number((i % 21) as f64)];
        for m in [0u64, 2, 3] {
            let t = match m {
                0 => ce::format_number(x),
                2 => ce::format::fixed(&args).unwrap().as_str().unwrap().into(),
                _ => ce::format::decimal(&args).unwrap().as_str().unwrap().into(),
            };
            vecrow(
                "number",
                16,
                bits,
                m,
                (i % 21) as u64,
                &[],
                &[],
                &[],
                t.as_bytes(),
            )
        }
    }
}
fn more_lists(){
    use ce::lists::*;
    for xs in [
        vec![],vec![Value::Number(-3.),Value::Number(7.)],
        vec![Value::str("海"),Value::Bool(false),Value::Number(-0.)],
        vec![Value::str("A"),Value::Unit],
        vec![Value::list(vec![Value::Bool(true)]),Value::list(vec![Value::NONE])],
        vec![Value::list(vec![]),Value::Number(1.)]
    ]{
        let a=seq(&xs);
        let v=sum(&xs).map(Value::Number);
        vecrow("lists",17,0,0,v.is_none() as u64,&a,&[],&[],&v.as_ref().map(val).unwrap_or_default());
        vecrow("lists",18,0,0,0,&a,&[],&[],&(flat_len(&xs).map_or(u32::MAX,|n|u32::try_from(n).unwrap())).to_le_bytes());
        vecrow("lists",19,0,0,0,&a,&[],&[],&seq(&flat(&xs)));
        for limit in [0,4,100]{
            let mut out=String::from("*");
            let status=match join_into(&xs,"|",limit,&mut out){Ok(())=>0,Err(JoinError::Type)=>1,Err(JoinError::TooLong)=>2};
            vecrow("lists",20,limit as u64,0,status,&a,b"|",b"*",out.as_bytes())
        }
    }
    let mut seed=1u64;
    for n in 0..32{
        let mut keys=vec![];
        for _ in 0..n{
            seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            keys.push(Value::Number((seed%7) as f64));
        }
        let xs:Vec<_>=(0..n).map(|i|Value::Number(i as f64)).collect();
        lists_observer::sort_by(&xs,&keys,n%2==0);
    }
}
fn more_calls(){
 use exact_plan::{builder::PlanBuilder,TypeKind};
 use Value::{Bool as b,Number as n};
 let mut builder=PlanBuilder::new(0,1);
 let ty=builder.primitive(TypeKind::Number);
 for i in 0..5{
    let initial=builder.constant(&n(i as f64));
    builder.slot(&format!("s{i}"),ty,initial);
 }
 let plan=builder.finish().unwrap();
 let program=|args:&[Value],ops:&[u8]|{
   let mut bytes=vec![];
   for i in 0..args.len(){bytes.push(6);word(&mut bytes,i)}
   bytes.extend(ops);
   bytes.push(40);
   observe_program(&plan,&bytes,0,args.to_vec());
 };
 let call=|id:u8,args:&[Value]|program(args,&[33,id]);
 for raw in [0x444b1ae4d6e2ef51,0xd1b0f287ca1d5254,0x4735732e8c3a1f79,0x4015fdbcffffffff,0x4015fdbd00000000] {
   for id in [52,53] { call(id,&[n(f64::from_bits(raw))]); }
 }
 for id in [38,56] { call(id,&[Value::str("꟝ɷ𝽀𝽁")]); }
 for op in 15..=26 { for x in [-0.,0.,1.,f64::NAN] { program(&[n(x),n(x)], &[op]); } }
 // Text operands: equal, unequal at the first or last unit, a prefix, and
 // UTF-16 order that differs from scalar order.
 for (left,right) in [("a","a"),("a","b"),("b","a"),("ab","a"),("a","ab"),("","a"),("",""),("é","e"),("abc","abd"),("😀","\u{ffff}"),("\u{ffff}","😀")]{
  for op in 15..=26 { program(&[Value::str(left),Value::str(right)], &[op]); }
 }
 let s=Value::str;
 let l=Value::list;
 let xs=l(vec![n(2.),n(1.),n(3.)]);
 for x in [-2.7,-1.5,-0.5,-0.,0.,0.5,1.,3.,65537.,f64::INFINITY,f64::NAN]{
  for id in [4,5,46,47,52,53,57]{call(id,&[n(x)])}
  for id in [6,7]{call(id,&[n(x),n(0.)])}
  call(33,&[xs.clone(),n(x)]);
  call(36,&[xs.clone(),n(x),n(3.)]);
  call(49,&[n(x),n(3.)]);
 }
 for a in ["","..","AΣ","Straße /🦉","&<>","\u{feff} 42.5e2\n","-0","3e-9999","1e999","🤔İ"]{
  for id in [2,3,4,20,21,23,38,45,56,62]{call(id,&[s(a)])}
  for id in [22,34,35,40,41]{call(id,&[s(a),s("")])}
  call(36,&[s(a),n(-2.),n(3.)]);
  call(37,&[s(a),s(""),s("-")]);
  program(&[s("field"),s(a)],&[46,1,0,0,0]);
 }
 for id in [2,3,24,54]{call(id,&[xs.clone()])}
 for id in [22,40]{call(id,&[xs.clone(),n(1.)])}
 call(28,&[xs.clone(),s("-")]);
 call(39,&[xs.clone(),xs.clone()]);
 call(55,&[xs.clone(),xs.clone(),b(false)]);
 call(58,&[l(vec![xs.clone(),xs.clone()])]);
 call(48,&[s("2024-02-29"),s("2023-04-01"),s("months")]);
 call(48,&[s("2023-02-29"),s("2023-04-01"),s("years")]);
 call(1,&[n(0.),n(0.),s("short"),s("")]);
 call(30,&[n(12.34),s("percent"),s(""),s("")]);
 program(&[xs],&[48,14,0,0,0,38,0,0,20]);
 let mut seed=41u64;
 for i in 0..96{
   seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
   for id in [52,53]{call(id,&[n(f64::from_bits(seed))])}
   let a=(seed as i32)as f64;
   let c=((seed>>32)as i32)as f64;
   program(&[n(a),n(c)],&[[15,16,17,18,19,21,22,23,24,25,26][i%11]]);
 }
}
fn more_routes(){
 let p=contract::compile(r#"routes nav
  home "/"
  item "/item/:id"
component Home
  state name = "abc"
  view
    text name
"#).unwrap();
 for loc in ["/","/item/42?q=hi#here"]{
    let (_,router)=routes::Routes::from_launch(&p,loc).unwrap();
    for id in [11,15,16,17]{
       observe_program(&p,&[6,0,0,0,0,33,id,40],0,vec![router.clone()]);
    }
    for id in [8,9,10,12,13,14,18]{
        for text in ["/","/item/42#leaf","/unknown","home","id"]{
           observe_program(&p,&[6,0,0,0,0,6,1,0,0,0,33,id,40],0,vec![router.clone(),Value::str(text)]);
        }
    }
    observe_program(&p,&[6,0,0,0,0,33,16,33,61,40],0,vec![router.clone()]);
    observe_program(&p,&[6,0,0,0,0,33,16,6,1,0,0,0,33,19,40],0,vec![router,Value::str("q")]);
 }
}

fn diagnostics(){
 use ce::{ReadSite,Trap::*};
 let p=untrusted::plan();
 let name=p.str(p.derives[0].name);
 let pc=13;
 for (tag,t) in [(1,Malformed{pc}),(2,StackUnderflow{pc}),(3,UnwrapNone{pc}),(4,TypeMismatch{pc,op:exact_plan::Opcode::Add}),
 (5,WriteNotDeclared{pc,slot:3}),(6,BadParam{pc,index:3}),(7,BadScope{pc,depth:3}),(8,BadField{pc,index:3}),
 (9,BadJump{pc,target:3}),(10,StringTooLong{pc}),(11,CallDepth{pc}),(12,ValueTooLarge{pc}),
 (13,ValueTooDeep{pc}),(14,IterationLimit{pc}),(15,RangeCount{pc,non_finite:true}),(16,PathParameter{pc}),
 (17,Arity{pc,expected:3}),(18,CallLimit{pc}),(19,NonFiniteKey{pc}),(20,NoResult)]{
   for (reader,id,site) in [(0,0,None),(1,0,Some(ReadSite::Derive(exact_plan::DerivesId(0)))),(2,5,Some(ReadSite::Binding(exact_plan::BindingsId(5)))),(4,5,Some(ReadSite::Region(5)))]{
    let scoped=match site{Some(s)=>t.clone().at(s),None=>t.clone()};
    for request in [false,true]{
     let mut args=vec![];
     for n in [tag,pc,15,3,reader,id,0,0]{word(&mut args,n)}
     let message=if request{scoped.request_message(&p)}else{scoped.message(&p)};
     vecrow("traps",23,request as u64,0,t.refused() as u64,&args,name.as_bytes(),&[],message.as_bytes());
    }
   }
 }

}

// Every leaf shape, including the four that carry text or an optional pc,
// under every reader site and every question, as message and request.
// The tuple is the replay's [leaf tag, pc, op, detail, reader, id,
// question, argument]; tag 21 keeps the high pc half in the op field.
fn more_diagnostics(){
 use ce::{QuestionSite as Q,ReadSite as R,Trap::*};
 use exact_plan::{builder::PlanBuilder,TypeKind,Opcode};
 let mut builder=PlanBuilder::new(0,1);
 let ty=builder.primitive(TypeKind::Number);
 let zero=builder.constant(&Value::Number(0.));
 builder.slot("count",ty,zero);
 let one=builder.constant(&Value::Number(1.));
 builder.slot("label",ty,one);
 let body=builder.constant(&Value::Number(2.));
 builder.derive("total_due",ty,body);
 builder.resource("feed","src",&[],ty,None);
 let p=builder.finish().unwrap();
 let mut leaves:Vec<([usize;4],&str,Trap)>=vec![];
 for pc in [0usize,13,u32::MAX as usize]{
  leaves.extend([
   ([1,pc,0,0],"",Malformed{pc}),([2,pc,0,0],"",StackUnderflow{pc}),([3,pc,0,0],"",UnwrapNone{pc}),
   ([4,pc,Opcode::Concat as usize,0],"",TypeMismatch{pc,op:Opcode::Concat}),
   ([5,pc,0,u32::MAX as usize],"",WriteNotDeclared{pc,slot:u32::MAX}),([6,pc,0,65535],"",BadParam{pc,index:65535}),
   ([7,pc,0,0],"",BadScope{pc,depth:0}),([8,pc,0,1],"",BadField{pc,index:1}),([9,pc,0,0],"",BadJump{pc,target:0}),
   ([10,pc,0,0],"",StringTooLong{pc}),([11,pc,0,0],"",CallDepth{pc}),([12,pc,0,0],"",ValueTooLarge{pc}),
   ([13,pc,0,0],"",ValueTooDeep{pc}),([14,pc,0,0],"",IterationLimit{pc}),([15,pc,0,0],"",RangeCount{pc,non_finite:false}),
   ([15,pc,0,1],"",RangeCount{pc,non_finite:true}),([16,pc,0,0],"",PathParameter{pc}),([17,pc,0,0],"",Arity{pc,expected:0}),
   ([18,pc,0,0],"",CallLimit{pc}),([19,pc,0,0],"",NonFiniteKey{pc}),
   ([24,pc,0,0],"width",MissingCapability{pc,capability:"width"}),
   ([24,pc,0,0],"dr\"aw\u{7f}\u{301}",MissingCapability{pc,capability:"dr\"aw\u{7f}\u{301}"}),
  ]);
 }
 leaves.push(([20,0,0,0],"",NoResult));
 for (pc,arg) in [(0usize,0usize),(13,6),(u32::MAX as usize,u32::MAX as usize),((u32::MAX as usize)+5,1)]{
  leaves.push(([21,pc&0xffffffff,pc>>32,arg],"",NonFiniteSourceArgument{pc:Some(pc),argument:arg}));
 }
 for arg in [0usize,4,u32::MAX as usize]{
  leaves.push(([25,0,0,arg],"",NonFiniteSourceArgument{pc:None,argument:arg}));
 }
 for text in ["unset.key. Repair the value","key","","esc\"ape\n\u{200b}. tail",". lead"]{
  leaves.push(([22,0,0,0],text,Constraint(text)));
 }
 for (slot,typed) in [(0usize,false),(1,true)]{
  let name=p.str(p.slots[slot].name);
  leaves.push(([23,slot,0,typed as usize],name,SlotValue{slot,typed}));
 }
 let sites:[(usize,usize,Option<R>,&str);5]=[(0,0,None,""),(1,0,Some(R::Derive(exact_plan::DerivesId(0))),"total_due"),
  (2,7,Some(R::Binding(exact_plan::BindingsId(7))),""),(3,0,Some(R::Resource(0)),"feed"),(4,u32::MAX as usize,Some(R::Region(u32::MAX)),"")];
 let questions:[(usize,usize,Option<Q>);8]=[(0,0,None),(1,0,Some(Q::Gate)),(2,0,Some(Q::Argument(0))),
  (2,u32::MAX as usize,Some(Q::Argument(u32::MAX as usize))),(3,0,Some(Q::List)),(4,0,Some(Q::Key)),(5,0,Some(Q::PageKey)),(6,0,Some(Q::Continuation))];
 for (tuple,text,leaf) in &leaves{
  for (reader,id,site,name) in &sites{
   for (question,arg,q) in &questions{
    let asked=match q{Some(q)=>leaf.clone().asking(*q),None=>leaf.clone()};
    let wrapped=match site{Some(s)=>asked.clone().at(*s),None=>asked.clone()};
    let kept=!matches!(wrapped,SlotValue{..});
    let (reader,id)=if kept{(*reader,*id)}else{(0,0)};
    for request in [false,true]{
     let mut args=vec![];
     for n in [tuple[0],tuple[1],tuple[2],tuple[3],reader,id,*question,*arg]{word(&mut args,n)}
     let message=if request{wrapped.request_message(&p)}else{wrapped.message(&p)};
     let shown=if reader!=0 {name.as_bytes()} else {b""};
     vecrow("traps",23,request as u64,0,leaf.refused() as u64,&args,shown,text.as_bytes(),message.as_bytes());
    }
   }
  }
 }
}

// Release-only wrapping (audit R3): an argument of usize::MAX prints as
// argument 0, as release Rust computes argument + 1. The tuple is the
// eight words of more_diagnostics followed by the high halves of detail
// and of the question's argument.
fn wide_diagnostics(){
 use ce::{QuestionSite as Q,ReadSite as R,Trap::*};
 use exact_plan::builder::PlanBuilder;
 let mut builder=PlanBuilder::new(0,1);
 let ty=builder.primitive(exact_plan::TypeKind::Number);
 builder.resource("feed","src",&[],ty,None);
 let p=builder.finish().unwrap();
 let max=usize::MAX;
 let mut cases:Vec<([usize;8],&str,Trap)>=vec![];
 for pc in [0usize,13,max]{
  for arg in [max,max-1]{
   cases.push(([21,pc&0xffffffff,pc>>32,arg,0,0,0,0],"",NonFiniteSourceArgument{pc:Some(pc),argument:arg}));
   cases.push(([21,pc&0xffffffff,pc>>32,arg,3,0,0,0],"feed",NonFiniteSourceArgument{pc:Some(pc),argument:arg}.at(R::Resource(0))));
  }
 }
 for arg in [max,max-1]{
  cases.push(([25,0,0,arg,0,0,0,0],"",NonFiniteSourceArgument{pc:None,argument:arg}));
  cases.push(([25,0,0,arg,3,0,2,max],"feed",NonFiniteSourceArgument{pc:None,argument:arg}.asking(Q::Argument(max)).at(R::Resource(0))));
 }
 for arg in [max,max-1,0]{
  cases.push(([1,13,0,0,3,0,2,arg],"feed",Malformed{pc:13}.asking(Q::Argument(arg)).at(R::Resource(0))));
  cases.push(([1,13,0,0,0,0,2,arg],"",Malformed{pc:13}.asking(Q::Argument(arg))));
 }
 for (t,name,trap) in &cases{
  for request in [false,true]{
   let mut args=vec![];
   for n in t{args.extend((*n as u32).to_le_bytes())}
   args.extend(((t[3] as u64)>>32).to_le_bytes()[..4].iter());
   args.extend(((t[7] as u64)>>32).to_le_bytes()[..4].iter());
   let message=if request{trap.request_message(&p)}else{trap.message(&p)};
   vecrow("traps",23,request as u64,0,trap.refused() as u64,&args,name.as_bytes(),&[],message.as_bytes());
  }
 }
}

// Marker observation (audit R3): run_marked looks up the u32 marker of a
// step and reads code[pc + 1], which release Rust wraps to code[0] at
// pc == usize::MAX. Each row lists the full step PCs, the code, the
// markers, and each callback's (index, binds) in order.
fn marks(){
 let p=exact_plan::builder::PlanBuilder::new(0,1).finish().unwrap();
 let wire=[3u8,3,3,40];
 let max=u64::MAX;
 let cases:[([u64;4],&[u8],&[u32]);9]=[
  ([max,1,2,3],&[37,0,0,0],&[3,u32::MAX]),
  ([max,1,2,3],&[3,0,0,0],&[3,u32::MAX]),
  ([max-1,1,2,3],&[37,0,0,0],&[u32::MAX-1]),
  ([1<<32,1,2,3],&[3,37],&[0,1]),
  ([(1<<32)+1,0,2,3],&[3,37,0,37],&[0,1,3]),
  ([0,1,2,3],&[3,37,3,40],&[0,2]),
  ([0,1,2,3],&[3,37,3,37],&[0,1,2,3]),
  ([2,1,0,3],&[3,3,3],&[1,1,2]),
  ([0,1,2,max],&[37,3,3,40],&[0,1,u32::MAX]),
 ];
 for (pcs,code,markers) in cases{
  let mut steps=ce::lower(&wire).unwrap();
  for (s,pc) in steps.iter_mut().zip(pcs){s.pc=pc as usize}
  let mut scope=Snap{n:0,reads:0,extra:vec![],routes:None,events:vec![]};
  let mut want=vec![];
  let _=ce::run_marked(&steps,code,&p,&mut scope,markers,|i,_,_,binds|{
   want.extend((i as u32).to_le_bytes());
   want.push(binds as u8);
   Ok(if binds{Some(Value::Number(i as f64))}else{None})
  });
  let mut a=vec![];
  for pc in pcs{a.extend(pc.to_le_bytes())}
  let mut c=vec![];
  for m in markers{c.extend(m.to_le_bytes())}
  vecrow("marks",24,0,0,0,&a,code,&c,&want);
 }
}

// Derived Debug of traps and sites, compact and alternate ({:#?}). Each
// trap row is ce_chain's layout: leaf [code, pc, op, detail] then
// outermost-first [site, id, 0, 0] rows, as u64 words, and the leaf text.
fn debug_forms(){
 use ce::{QuestionSite as Q,ReadSite as R,Trap::*};
 use exact_plan::{DerivesId,BindingsId,Opcode};
 use trap_words::*;
 let max=usize::MAX;
 let mut leaves=vec![NoResult,Constraint(""),Constraint("esc\"ape\n\u{200b}{x}, (y)"),
  MissingCapability{pc:3,capability:"dr\"aw\u{7f}\u{301}"},SlotValue{slot:0,typed:false},SlotValue{slot:max,typed:true},
  NonFiniteSourceArgument{pc:None,argument:max},NonFiniteSourceArgument{pc:Some(max),argument:0}];
 for pc in [0usize,13,u32::MAX as usize,max]{
  leaves.extend([Malformed{pc},StackUnderflow{pc},UnwrapNone{pc},TypeMismatch{pc,op:Opcode::Concat},TypeMismatch{pc,op:Opcode::Add},
   WriteNotDeclared{pc,slot:u32::MAX},BadParam{pc,index:65535},BadScope{pc,depth:0},BadField{pc,index:1},BadJump{pc,target:7},
   StringTooLong{pc},CallDepth{pc},ValueTooLarge{pc},ValueTooDeep{pc},IterationLimit{pc},RangeCount{pc,non_finite:false},
   RangeCount{pc,non_finite:true},PathParameter{pc},Arity{pc,expected:max},CallLimit{pc},NonFiniteKey{pc}]);
 }
 let reads=[R::Derive(DerivesId(0)),R::Binding(BindingsId(7)),R::Resource(max),R::Region(u32::MAX)];
 let asks=[Q::Gate,Q::Argument(0),Q::Argument(max),Q::List,Q::Key,Q::PageKey,Q::Continuation];
 let mut traps=vec![];
 for (i,leaf) in leaves.iter().enumerate(){
  traps.push(leaf.clone());
  traps.push(Reader{site:reads[i%4],cause:Box::new(leaf.clone())});
  traps.push(Question{site:asks[i%7],cause:Box::new(leaf.clone())});
  traps.push(Reader{site:reads[(i+1)%4],cause:Box::new(Question{site:asks[(i+3)%7],cause:Box::new(Reader{site:reads[(i+2)%4],cause:Box::new(leaf.clone())})})});
 }
 for t in &traps{
  let (e,text)=project(t);
  let mut a=vec![];
  for w in &e{a.extend(w.to_le_bytes())}
  vecrow("debug",25,0,0,0,&a,text.as_bytes(),&[],format!("{t:?}").as_bytes());
  vecrow("debug",25,1,0,0,&a,text.as_bytes(),&[],format!("{t:#?}").as_bytes());
 }
 // PartialEq: each trap with itself, with its neighbours, and near misses
 // that differ in one field.
 let words=|e:&[u64]|{let mut a=vec![];for w in e{a.extend(w.to_le_bytes())};a};
 let mut pairs:Vec<(Trap,Trap)>=vec![];
 for (i,t) in traps.iter().enumerate(){
  pairs.push((t.clone(),t.clone()));
  pairs.push((t.clone(),traps[(i+1)%traps.len()].clone()));
  pairs.push((t.clone(),traps[(i+4)%traps.len()].clone()));
 }
 let rd=|s:R,t:Trap|Reader{site:s,cause:Box::new(t)};
 let qu=|s:Q,t:Trap|Question{site:s,cause:Box::new(t)};
 pairs.extend([
  (Malformed{pc:13},Malformed{pc:14}),(Malformed{pc:13},StackUnderflow{pc:13}),
  (Constraint("a"),Constraint("b")),(Constraint("a"),Constraint("ab")),(Constraint(""),Constraint("")),
  (TypeMismatch{pc:1,op:Opcode::Add},TypeMismatch{pc:1,op:Opcode::Concat}),
  (RangeCount{pc:1,non_finite:true},RangeCount{pc:1,non_finite:false}),
  (NonFiniteSourceArgument{pc:Some(0),argument:1},NonFiniteSourceArgument{pc:None,argument:1}),
  (NonFiniteSourceArgument{pc:Some(0),argument:1},NonFiniteSourceArgument{pc:Some(0),argument:2}),
  (MissingCapability{pc:1,capability:"x"},MissingCapability{pc:1,capability:"y"}),
  (SlotValue{slot:1,typed:true},SlotValue{slot:1,typed:false}),
  (rd(R::Derive(DerivesId(0)),NoResult),rd(R::Derive(DerivesId(1)),NoResult)),
  (rd(R::Resource(0),NoResult),rd(R::Region(0),NoResult)),
  (rd(R::Binding(BindingsId(2)),NoResult),rd(R::Binding(BindingsId(2)),NoResult)),
  (qu(Q::Argument(0),NoResult),qu(Q::Argument(1),NoResult)),
  (qu(Q::Gate,NoResult),qu(Q::List,NoResult)),
  (rd(R::Derive(DerivesId(0)),qu(Q::Key,NoResult)),qu(Q::Key,rd(R::Derive(DerivesId(0)),NoResult))),
  (rd(R::Derive(DerivesId(0)),NoResult),NoResult),
 ]);
 for (x,y) in &pairs{
  let (a,at)=project(x);
  let (b,bt)=project(y);
  vecrow("debug",27,at.len() as u64,0,0,&words(&a),&words(&b),[at.as_bytes(),bt.as_bytes()].concat().as_slice(),&[(x==y) as u8]);
 }
 for x in &reads{
  for y in &reads{
   let (a,b)=(read_tag(x),read_tag(y));
   vecrow("debug",27,0,0,0,&words(&[a.0,a.1]),&words(&[b.0,b.1]),&[],&[(x==y) as u8]);
  }
 }
 for x in &asks{
  for y in &asks{
   let (a,b)=(question_tag(x),question_tag(y));
   vecrow("debug",27,0,0,0,&words(&[a.0,a.1]),&words(&[b.0,b.1]),&[],&[(x==y) as u8]);
  }
 }
 for s in reads{
  let (tag,id)=read_tag(&s);
  vecrow("debug",26,0,tag,id,&[],&[],&[],format!("{s:?}").as_bytes());
  vecrow("debug",26,1,tag,id,&[],&[],&[],format!("{s:#?}").as_bytes());
 }
 for s in asks{
  let (tag,id)=question_tag(&s);
  vecrow("debug",26,0,tag,id,&[],&[],&[],format!("{s:?}").as_bytes());
  vecrow("debug",26,1,tag,id,&[],&[],&[],format!("{s:#?}").as_bytes());
 }
}

// Trap and site projections into ce_chain's layout, shared by the Debug,
// PartialEq and shared-API rows.
mod trap_words {
 use super::*;
 use ce::{QuestionSite as Q,ReadSite as R,Trap::*};
 pub fn read_tag(s:&R)->(u64,u64){match s{R::Derive(d)=>(1,d.0 as u64),R::Binding(b)=>(2,b.0 as u64),R::Resource(i)=>(3,*i as u64),R::Region(i)=>(4,*i as u64)}}
 pub fn question_tag(s:&Q)->(u64,u64){match s{Q::Gate=>(5,0),Q::Argument(n)=>(6,*n as u64),Q::List=>(7,0),Q::Key=>(8,0),Q::PageKey=>(9,0),Q::Continuation=>(10,0)}}
 pub fn project(t:&Trap)->(Vec<u64>,&'static str){
  let mut rows=vec![];
  let mut node=t;
  loop{
   match node{
    Reader{site,cause}=>{let (a,b)=read_tag(site);rows.extend([a,b,0,0]);node=cause}
    Question{site,cause}=>{let (a,b)=question_tag(site);rows.extend([a,b,0,0]);node=cause}
    _=>break,
   }
  }
  let (leaf,text):([u64;4],&'static str)=match node{
   Malformed{pc}=>([1,*pc as u64,0,0],""),StackUnderflow{pc}=>([2,*pc as u64,0,0],""),UnwrapNone{pc}=>([3,*pc as u64,0,0],""),
   TypeMismatch{pc,op}=>([4,*pc as u64,*op as u64,0],""),WriteNotDeclared{pc,slot}=>([5,*pc as u64,0,*slot as u64],""),
   BadParam{pc,index}=>([6,*pc as u64,0,*index as u64],""),BadScope{pc,depth}=>([7,*pc as u64,0,*depth as u64],""),
   BadField{pc,index}=>([8,*pc as u64,0,*index as u64],""),BadJump{pc,target}=>([9,*pc as u64,0,*target as u64],""),
   StringTooLong{pc}=>([10,*pc as u64,0,0],""),CallDepth{pc}=>([11,*pc as u64,0,0],""),ValueTooLarge{pc}=>([12,*pc as u64,0,0],""),
   ValueTooDeep{pc}=>([13,*pc as u64,0,0],""),IterationLimit{pc}=>([14,*pc as u64,0,0],""),
   RangeCount{pc,non_finite}=>([15,*pc as u64,0,*non_finite as u64],""),PathParameter{pc}=>([16,*pc as u64,0,0],""),
   Arity{pc,expected}=>([17,*pc as u64,0,*expected as u64],""),CallLimit{pc}=>([18,*pc as u64,0,0],""),
   NonFiniteKey{pc}=>([19,*pc as u64,0,0],""),NoResult=>([20,0,0,0],""),
   NonFiniteSourceArgument{pc:Some(pc),argument}=>([21,*pc as u64,0,*argument as u64],""),
   NonFiniteSourceArgument{pc:None,argument}=>([25,0,0,*argument as u64],""),
   Constraint(s)=>([22,0,0,0],*s),SlotValue{slot,typed}=>([23,*slot as u64,0,*typed as u64],""),
   MissingCapability{pc,capability}=>([24,*pc as u64,0,0],*capability),
   Reader{..}|Question{..}=>unreachable!(),
  };
  let mut e=leaf.to_vec();
  e.extend(rows);
  (e,text)
 }
}

// The published shared API (audit round 4, R7 to R10): host-free programs
// as Rust's lower, run_at_depth, Trap::message, request_message and
// refused answer them, and value pairs as equal answers them. Replayed by
// oracle/shared_replay.lsrk through the vendored shared/ files only. A
// program whose Rust run touches the scope is not recorded, so a K
// request for host data is a difference, not a harness artefact.
mod shared_rows {
 use super::*;
 use std::cell::Cell;
 use exact_plan::builder::PlanBuilder;
 struct Bare(Cell<bool>);
 impl Bare{fn hit(&self,pc:usize)->Trap{self.0.set(true);Trap::Malformed{pc}}}
 impl Scope for Bare {
  fn slot(&mut self,_:SlotsId,pc:usize)->Result<Value,Trap>{Err(self.hit(pc))}
  fn derive(&mut self,_:u32,pc:usize)->Result<Value,Trap>{Err(self.hit(pc))}
  fn resource(&mut self,_:u32,_:ce::ResourcePart,pc:usize)->Result<Value,Trap>{Err(self.hit(pc))}
  fn executable(&self,_:u32)->Option<std::rc::Rc<[ce::Step]>>{self.0.set(true);None}
  fn cut(&self,_:Option<u32>)->Option<u16>{self.0.set(true);None}
  fn param(&self,_:u16,pc:usize)->Result<Value,Trap>{Err(self.hit(pc))}
  fn index(&self,_:u16,pc:usize)->Result<Value,Trap>{Err(self.hit(pc))}
  fn bound(&self,_:u16,pc:usize)->Result<Value,Trap>{Err(self.hit(pc))}
  fn item(&self,_:u16,pc:usize)->Result<Value,Trap>{Err(self.hit(pc))}
  fn store(&mut self,_:SlotsId,_:Value,pc:usize)->Result<(),Trap>{Err(self.hit(pc))}
  fn demand(&mut self,_:usize,_:ce::Demand,pc:usize)->Result<(),Trap>{Err(self.hit(pc))}
  fn mutation(&mut self,_:usize,_:bool,pc:usize)->Result<Value,Trap>{Err(self.hit(pc))}
  fn resource_failure(&mut self,_:usize,pc:usize)->Result<Value,Trap>{Err(self.hit(pc))}
  fn mutation_failure(&mut self,_:usize,pc:usize)->Result<Value,Trap>{Err(self.hit(pc))}
  fn clock(&mut self)->Option<f64>{self.0.set(true);None}
  fn routes(&self)->Option<&routes::Routes>{self.0.set(true);None}
 }
 // The plan projection ce_eval_resume takes: six table lengths, then the
 // field count of each type.
 fn plan_bytes(p:&Plan)->Vec<u8>{
  let mut b=vec![];
  for l in [p.strings.len(),p.slots.len(),p.derives.len(),p.types.len(),p.resources.len(),p.mutations.len()]{word(&mut b,l)}
  for ty in &p.types{word(&mut b,ty.fields.len as usize)}
  b
 }
 fn row(wire:&[u8],p:&Plan,depth:usize)->bool{
  let mut want=vec![];
  match ce::lower(wire){
   Err(e)=>{want.push(1);want.extend(e.as_bytes())}
   Ok(steps)=>{
    want.push(0);
    word(&mut want,steps.len());
    for s in &steps{want.extend((s.pc as u64).to_le_bytes())}
    let mut scope=Bare(Cell::new(false));
    let r=ce::run_at_depth(&steps,p,&mut scope,depth);
    if scope.0.get(){return false}
    match r{
     Ok(v)=>{want.push(0);enc_mode(&v,&mut want,true)}
     Err(t)=>{
      let (e,_)=trap_words::project(&t);
      assert_eq!(e.len(),4,"{t:?}");
      want.push(2);
      want.extend((e[0] as u32).to_le_bytes());
      want.extend(e[1].to_le_bytes());
      want.extend((e[2] as u32).to_le_bytes());
      want.extend(e[3].to_le_bytes());
      want.push(t.refused() as u8);
      for m in [t.message(p),t.request_message(p)]{word(&mut want,m.len());want.extend(m.as_bytes())}
     }
    }
   }
  }
  vecrow("shared",28,depth as u64,0,0,wire,&plan_bytes(p),&[],&want);
  true
 }
 fn num(w:&mut Vec<u8>,x:f64){w.push(0);w.extend(x.to_bits().to_le_bytes())}
 pub fn harvest(){
  let empty=Plan::default();
  let mut slots=PlanBuilder::new(0,1);
  let ty=slots.primitive(exact_plan::TypeKind::Number);
  let zero=slots.constant(&Value::Number(0.));
  for name in ["a","b","c"]{slots.slot(name,ty,zero);}
  let slots=slots.finish().unwrap();
  let mut recorded=0;
  // Depth (R7): a store at depth 1 or more is WriteNotDeclared with the
  // slot as detail; at depth 0 Rust asks the scope, so it is not recorded.
  for slot in [0u8,2]{
   let mut w=vec![];
   num(&mut w,1.5);
   w.extend([34,slot,0,0,0,40]);
   for depth in [0usize,1,2,63,64,65]{recorded+=row(&w,&slots,depth) as usize}
  }
  // Long programs (R10): PCs past 255 in the step table.
  for k in [28usize,29,30,255,256,300,1000]{
   for tail in [&[3u8,15][..],&[40],&[36,36,36,36],&[29,9,0,0,0]]{
    let mut w=vec![];
    for i in 0..k{num(&mut w,i as f64)}
    w.extend(tail);
    recorded+=row(&w,&empty,0) as usize;
   }
  }
  // Refused traps (R8) and traps that carry a detail (R10).
  for (x,id) in [(f64::NAN,57u8),(-1.,57),(2.5,57),(3.,57),(f64::INFINITY,57),(4.,5),(4.5,47)]{
   let mut w=vec![];
   num(&mut w,x);
   w.extend([33,id,40]);
   recorded+=row(&w,&empty,0) as usize;
  }
  for depth in [63usize,64,65,70]{
   let mut w=vec![];
   num(&mut w,1.);
   for _ in 0..depth{w.extend([14,1,0,0,0])}
   w.push(40);
   recorded+=row(&w,&empty,0) as usize;
  }
  for (op,arg) in [(38u8,0u16),(38,1),(38,65535),(12,0),(12,3)]{
   let mut w=vec![];
   num(&mut w,1.);
   w.push(37);
   num(&mut w,2.);
   w.push(op);
   w.extend(arg.to_le_bytes());
   w.push(40);
   recorded+=row(&w,&empty,0) as usize;
  }
  // Generated host-free programs.
  let numbers=[0.,1.,-1.,2.5,f64::NAN,f64::INFINITY,f64::NEG_INFINITY,-0.,1e308,3.,0.5,4294967296.,1e-320];
  let calls=[2u8,3,4,5,6,7,22,23,24,28,34,35,36,37,38,39,40,41,45,46,47,52,53,54,56,58,62];
  let simple=[3u8,4,5,15,16,17,18,19,20,21,22,23,24,25,26,27,28,32,36,37,39,40];
  let mut seed=0x9e3779b97f4a7c15u64;
  let mut next=|n:u64|{seed^=seed<<13;seed^=seed>>7;seed^=seed<<17;seed%n};
  let mut tries=0;
  while recorded<4000 && tries<200000{
   tries+=1;
   let mut w=vec![];
   let ops=1+next(12);
   for _ in 0..ops{
    match next(16){
     0..=3=>num(&mut w,numbers[next(numbers.len() as u64) as usize]),
     4=>w.extend([1,next(3) as u8]),
     5..=8=>w.push(simple[next(simple.len() as u64) as usize]),
     9=>{w.push(14);w.extend((next(4) as u32).to_le_bytes())}
     10=>{w.push(29+next(3) as u8);w.extend((next(40) as u32).to_le_bytes())}
     11=>{w.push(38);w.extend((next(3) as u16).to_le_bytes())}
     12=>{w.push(12);w.extend((next(3) as u16).to_le_bytes())}
     13|14=>{w.push(33);w.push(calls[next(calls.len() as u64) as usize])}
     _=>w.push(61+next(195) as u8),
    }
   }
   if next(4)!=0{w.push(40)}
   let depth=[0usize,0,0,0,1,63,64][next(7) as usize];
   recorded+=row(&w,&empty,depth) as usize;
  }
  assert!(recorded>=4000,"{recorded} shared rows in {tries} tries");
  // Equality (R9) on numbers that differ only in bits, and other values.
  let s=Value::str;
  let mut values:Vec<Value>=numbers.iter().map(|x|Value::Number(*x)).collect();
  values.extend([Value::Number(f64::from_bits(0x7ff8000000000001)),Value::Number(f64::from_bits(0xfff8000000000000)),
   Value::Bool(true),Value::Bool(false),Value::Unit,Value::NONE,Value::some(Value::Number(f64::NAN)),Value::some(Value::Number(-0.)),
   s(""),s("a"),s("海"),Value::list(vec![]),Value::list(vec![Value::Number(0.),s("a")]),Value::list(vec![Value::Number(-0.),s("a")]),
   Value::list(vec![Value::Number(f64::NAN)]),Value::record(vec![Value::Number(1.),Value::NONE])]);
  for a in &values{
   for b in &values{
    let r=match ce::equal(a,b){Some(true)=>1u8,Some(false)=>0,None=>2};
    vecrow("shared",29,0,0,0,&val(a),&val(b),&[],&[r]);
   }
  }
 }
}

