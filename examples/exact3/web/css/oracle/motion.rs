use std::{cell::RefCell,collections::BTreeSet};
#[derive(Default)]
struct Motion { enabled:bool, wasm:bool, photo_geometry:bool }
#[derive(PartialEq)]
enum BindingKind { Prop,Style }
struct BindingsRow {kind:BindingKind, id:u16, expr:bool}
type BindingsId=u32;
struct Handler { event:EventKind }
#[derive(Default)]
struct Facts {motion:Motion,part_rules:RefCell<BTreeSet<String>>}
#[derive(Default)]
struct Plan {handlers:Vec<Handler>, bindings:Vec<BindingsRow>, facts:Facts}
mod events {pub(super) fn binding_declares_gesture(_: &super::Plan, expr:bool)->bool {expr}}
mod expr {pub struct Scope;}
mod census {
    pub struct Census(pub usize);
    impl Census {
        pub(super) fn expression(&mut self,_:&super::Plan,_:bool,_:&super::expr::Scope,_:&str)->String{
            self.0+=1;
            "a.λ[0]".into()
        }
    }
}
mod bindings {
    pub(super) fn value(_: &super::Plan,_:bool,_:&super::expr::Scope,_:u32,_:String,_:&mut super::census::Census)->Result<String,String>{unreachable!()}
}
fn hex(s:&str)->String {s.bytes().map(|x|format!("{x:02x}")).collect()}
fn main(){
    for &event in EVENTS {
        println!("event {} 0 {}", event as u32,is_motion_event(event));
        for word in [0,77,65536+77,65536+241,65536+219,196608+219,196608+218] {
            let p=Plan { handlers:vec![Handler{event}],bindings:vec![BindingsRow {
                kind:if word&65536==0 {BindingKind::Style} else {BindingKind::Prop},id:word as u16,expr:word&131072!=0
            }],..Default::default()};
            let m=Motion::detect(&p);
            println!("detect {} {word} {}",event as u32,m.enabled as u32+2*m.wasm as u32+4*m.photo_geometry as u32);
        }
    }
    for flags in [0,1,3,7] {
        let mut plan=Plan::default();
        plan.facts.motion=Motion {enabled:flags!=0,wasm:flags&2!=0,photo_geometry:flags==7};
        let s=runtime(&plan);
        let rule=plan.facts.part_rules.borrow().iter().cloned().collect::<String>();
        let js=if flags&2!=0 {select_template(include_str!("motion-runtime.js"),"photo",flags==7)} else {String::new()};
        for (i,v) in [s.as_str(),&rule,DYNAMIC_STYLE_HELPER_JS,WASM_FIX,&js].iter().enumerate() {
            println!("emit {flags} {i} {}",hex(v));
        }
    }
    for id in 0..=256 {
        let mut census=census::Census(0);
        let b=BindingsRow{kind:BindingKind::Style,id,expr:false};
        let v=dynamic_style(&Plan::default(),0,&b,&expr::Scope,true,&mut census,"site").unwrap();
        println!("style {id} {} {}",v.is_some() as usize+census.0,hex(&v.unwrap_or_default()));
    }
}
