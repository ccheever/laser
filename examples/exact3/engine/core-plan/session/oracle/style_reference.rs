// The same mount expression and binder as the pin, with providers
// that reveal which callback was invoked and can refuse preparation.
use super::record_bytes;
use exact_plan::{BindingsRow, Plan};
mod code {
    include!("scan.rs");
}
use exact_core_plan::BOUND_STYLE;
fn binding_name(_: &BindingsRow) -> &'static str { "style" }
struct Links { styles: Option<StyleUnit> }
#[derive(Clone, Copy)]
enum Field { Other, Style(u32) }
trait BoundStyle {
    fn observed(&self) -> u64;
}
struct Reply(u64);
impl BoundStyle for Reply {
    fn observed(&self) -> u64 { self.0 }
}
type Bind = fn(&Plan, &BindingsRow, bool) -> Option<Box<dyn BoundStyle>>;
struct Paint { bind: Option<Bind> }
struct StyleUnit { paint: Option<Paint>, bind: Option<Bind>, parse: bool }
fn ordinary(_: &Plan, _: &BindingsRow, ok: bool) -> Option<Box<dyn BoundStyle>> {
    ok.then(|| Box::new(Reply(1)) as Box<_>)
}
fn host(_: &Plan, _: &BindingsRow, ok: bool) -> Option<Box<dyn BoundStyle>> {
    ok.then(|| Box::new(Reply(2)) as Box<_>)
}

include!("stock_bound.rs");

pub fn cases() {
    let source=r##"component App
  state active = true
  action toggle
    active = !active
  view
    view width=78 background-color=(active ? "#111111" : "#222222")
      text "example" color=(active ? "#444444" : "#555555")
"##;
    let p=Plan::decode(&contract::compile(source).unwrap().encode()).unwrap();
    let mut literal=false;
    let mut computed=false;
    for (id, b) in p.bindings.iter().enumerate() {
        let bytes=p.code(b.expr);
        if code::Scan::default().literal(bytes).is_ok() {literal=true;} else {computed=true;}
        for kind in 0..3 {
            for mask in 0..64 {
                let field=if kind==1 {Field::Style(0)} else {Field::Other};
                let links=Links {styles:(mask&2!=0).then_some(StyleUnit {
                    bind:(mask&4!=0).then_some(ordinary as Bind),
                    paint:(mask&8!=0).then_some(Paint {bind:(mask&16!=0).then_some(host as Bind)}),
                    parse: mask&32!=0,
                })};
                let result=if mask&1==0 {choose::<0>(&p,b,field,kind==2,links)}
                    else {choose::<BOUND_STYLE>(&p,b,field,kind==2,links)};
                let observed=match result {
                    Ok(None)=>0,
                    Ok(Some(bound))=>bound.observed(),
                    Err(e) if e=="link the computed style"=>8,
                    Err(e) if e=="unrepresented style alternative for style"=>9,
                    Err(e)=>panic!("{e}"),
                };
                record_bytes("bound_style",137,bytes,&[],&[id as u64,kind,mask],0,&[id as u64,observed]);
            }
        }
    }
    assert!(literal && computed);
}

pub fn live() {
    let source=r##"component App
  state active = true
  action toggle
    active = !active
  view
    view min-width=(active ? 78 : 42) background-color=(active ? "#111111" : "#222222")
      text "example" color=(active ? "#444444" : "#555555")
"##;
    let plan=Plan::decode(&contract::compile(source).unwrap().encode()).unwrap();
    let mut session=exact_core_plan::boot_selected(
        &plan,1,Default::default(),"/",0.,
        exact_core_link::dynamic(exact_core_plan::StyleColumn::Web),
    ).unwrap();
    for _ in 0..2 {
        session.action(exact_plan::ActionsId(0), &[]).unwrap();
    }
}
