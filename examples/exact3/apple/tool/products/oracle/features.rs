// The marked regions are original Rust from build.rs at the pin. Every
// provider call becomes one numbered request whose answer comes from a
// seeded generator. A provider that pushes sources pushes "@q<ordinal>".
#![allow(dead_code,unused_variables,unused_assignments,unused_mut,unused_imports,non_snake_case)]
use std::cell::RefCell;
use std::path::{Path,PathBuf};
type Result<T> = std::result::Result<T,String>;

struct Log { asked: Vec<(u32,u32,u32)>, seed: u64, sparse: u64 }
thread_local!{ static LOG: RefCell<Log> = RefCell::new(Log{asked:vec![],seed:0,sparse:0}); }
fn next(seed:&mut u64)->u64 {
    *seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    *seed>>33
}
// Answer shapes: one bit for a predicate, 15 host bits, three bits for
// owner and dialogs. A fallible provider fails one time in sixteen.
fn answer(id:u32,r:u64)->u32 {
    let fail=if r%16==0 {0x8000_0000} else {0};
    let r=(r/16) as u32;
    match id {
        2|23 => fail,
        4 => fail|(r&0x7fff),
        6|16 => r&7,
        24 => if r&1==0 {0} else {r&7},
        26 => (r%8==0) as u32,
        _ => r&1,
    }
}
fn ask(id:u32,args:u32)->u32 {
    LOG.with(|l| {
        let mut l=l.borrow_mut();
        let r=next(&mut l.seed);
        // A sparse case answers false or zero all but one time in `sparse`.
        // Its host answer selects one host, so each host decides alone.
        let a=if l.sparse>1 && id==4 {1<<(r/64)%15}
            else if l.sparse>1 && r%l.sparse!=0 {0}
            else {answer(id,r/64)};
        l.asked.push((id,args,a));
        a
    })
}
fn ordinal()->usize { LOG.with(|l| l.borrow().asked.len()) }
fn bit(a:u32,i:u32)->bool { a>>i&1!=0 }
fn root()->PathBuf { PathBuf::new() }

pub struct Plan;
mod exact_plan {
    #[derive(Clone,Copy,PartialEq)]
    pub enum EventKind { Change, Key, Input, Hover, Focus, Blur }
}
mod selection {
    use super::*;
    pub fn sdui(_:&Plan)->bool { ask(1,0)!=0 }
    pub fn native(_:&Plan,name:&str)->bool {
        ask(match name {"Image"=>3,"Head"=>11,"Field"=>30,_=>unreachable!()},0)!=0
    }
    pub fn image_control_hit(_:&Plan)->bool { ask(5,0)!=0 }
    pub fn accessibility(_:&Plan)->bool { ask(7,0)!=0 }
    pub fn test_identifiers(_:&Plan)->bool { ask(8,0)!=0 }
    pub fn visual_effects(_:&Plan)->bool { ask(9,0)!=0 }
    pub fn snap(_:&Plan)->bool { ask(10,0)!=0 }
    pub fn landmarks(_:&Plan)->bool { ask(12,0)!=0 }
    pub fn colour_scopes(_:&Plan)->bool { ask(13,0)!=0 }
    pub fn hrefs(_:&Plan)->bool { ask(15,0)!=0 }
    pub fn fold_env(_:&Plan)->bool { ask(17,0)!=0 }
    pub fn viewport(_:&Plan)->bool { ask(18,0)!=0 }
    pub fn header_search(_:&Plan)->bool { ask(19,0)!=0 }
    pub fn navigation_chrome(_:&Plan)->bool { ask(21,0)!=0 }
    pub fn viewport_preferences(_:&Plan)->bool { ask(22,0)!=0 }
    pub fn alerts(_:&Plan)->bool { ask(25,0)!=0 }
    pub fn field_insets(_:&Plan)->bool { ask(31,0)!=0 }
    pub fn textarea(_:&Plan)->bool { ask(32,0)!=0 }
    pub fn growing_textarea(_:&Plan)->bool { ask(33,0)!=0 }
    pub fn field_policy(_:&Plan)->bool { ask(34,0)!=0 }
    pub fn field_submit(_:&Plan)->bool { ask(35,0)!=0 }
    pub fn accessibility_hidden(_:&Plan)->bool { ask(36,0)!=0 }
    pub fn status_announcements(_:&Plan)->bool { ask(37,0)!=0 }
    pub fn prompt_fields(_:&Plan)->bool { ask(39,0)!=0 }
    pub fn field_handles(_:&Plan,kind:exact_plan::EventKind)->bool {
        use exact_plan::EventKind::*;
        ask(match kind {Change=>40,Key=>41,Input=>43,_=>unreachable!()},0)!=0
    }
    pub fn hover_handler(_:&Plan)->bool { ask(42,0)!=0 }
    pub fn separator_keys(_:&Plan)->bool { ask(47,0)!=0 }
    pub fn native_hints(_:&Plan)->bool { ask(48,0)!=0 }
    pub fn inline_paragraphs(_:&Plan)->bool { ask(49,0)!=0 }
    pub fn typography(_:&Plan)->bool { ask(50,0)!=0 }
}
mod admit {
    use super::*;
    pub fn bar_menu_nodes(_:&Plan)->Vec<u32> { if ask(20,0)!=0 {vec![0]} else {vec![]} }
}
mod exact_core_link {
    use super::*;
    pub fn plan_uses_set_scheme(_:&Plan)->bool { ask(14,0)!=0 }
    pub fn plan_uses_field_commands(_:&Plan)->bool { ask(29,0)!=0 }
}
mod exact_core_plan { pub mod presentation {
    use crate::*;
    pub fn hears_pan(_:&Plan)->bool { ask(45,0)!=0 }
} }
mod prebuilt {
    use super::*;
    pub fn authored_inert(_:&Plan)->bool { ask(38,0)!=0 }
}
mod fs {
    use super::*;
    pub fn write(_:PathBuf,_:Vec<u8>)->std::io::Result<()> {
        if ask(2,0)!=0 { Err(std::io::Error::other("write")) } else { Ok(()) }
    }
}
fn fold_sdk_source(_:&str)->Result<PathBuf> {
    let n=ordinal();
    if ask(23,0)!=0 { Err("fold".into()) } else { Ok(PathBuf::from(format!("@q{n}"))) }
}
pub struct Selected { core: bool, dynamic: bool, pub date_picker: bool, pub bar_menus: bool, gestures: bool }
impl Selected {
    fn is_core(&self)->bool { self.core }
    fn is_dynamic_core(&self)->bool { self.dynamic }
    fn set_gestures(&mut self,g:bool) { self.gestures=g }
}
mod swift_link {
    use super::*;
    #[derive(Default)]
    pub struct OptInHosts {
        pub video: bool, pub native_views: bool, pub select_control: bool, pub slider: bool,
        pub switch_control: bool, pub date_picker: bool, pub material: bool, pub box_shadow: bool,
        pub uses_transform: bool, pub transform: bool, pub scroll_edge: bool, pub refresh: bool,
        pub motion: bool, pub native_tab_bar: bool, pub custom_fonts: bool, pub app_fonts: Vec<String>,
    }
    pub fn select_opt_in_hosts(_:&Plan,_:&Path,canvas:bool,resident:bool,dynamic:bool,
        sources:&mut Vec<PathBuf>,_:&mut Selected)->Result<OptInHosts> {
        let n=ordinal();
        let a=ask(4,canvas as u32|(resident as u32)<<1|(dynamic as u32)<<2);
        if a>>31!=0 { return Err("hosts".into()) }
        sources.push(PathBuf::from(format!("@q{n}")));
        Ok(OptInHosts{video:bit(a,0),native_views:bit(a,1),select_control:bit(a,2),slider:bit(a,3),
            switch_control:bit(a,4),date_picker:bit(a,5),material:bit(a,6),box_shadow:bit(a,7),
            uses_transform:bit(a,8),transform:bit(a,9),scroll_edge:bit(a,10),refresh:bit(a,11),
            motion:bit(a,12),native_tab_bar:bit(a,13),custom_fonts:bit(a,14),app_fonts:vec![]})
    }
}
mod images {
    use super::*;
    #[derive(Default,Clone,Copy)]
    pub struct ImageEvents { any: bool }
    impl ImageEvents {
        pub fn select(_:&Plan,images:bool,all:bool)->Self {
            ImageEvents{any:ask(6,images as u32|(all as u32)<<1)&1!=0}
        }
        pub fn any(self)->bool { self.any }
    }
}
mod swift_hooks {
    use super::*;
    pub struct OwnerPolicy { pub enabled: bool, pub routed: bool, pub element_scroll: bool }
    pub fn owner_policy(_:&Plan)->OwnerPolicy {
        let a=ask(16,0);
        OwnerPolicy{enabled:bit(a,0),routed:bit(a,1),element_scroll:bit(a,2)}
    }
    pub fn needs_gesture_bridge(_:&Plan)->bool { ask(44,0)!=0 }
    pub fn plan_uses_gesture_commits(_:&Plan)->bool { ask(46,0)!=0 }
}
mod captured_inputs {
    use super::*;
    #[derive(Clone,Copy)]
    pub struct DialogEntries { pub commands: bool, pub guards: bool }
    impl DialogEntries {
        pub fn for_plan(_:&Plan,canvas:bool,resident:bool,companion:bool)->Option<Self> {
            let a=ask(24,canvas as u32|(resident as u32)<<1|(companion as u32)<<2);
            (a&1!=0).then_some(DialogEntries{commands:bit(a,1),guards:bit(a,2)})
        }
    }
    pub fn add_editor_sources(sources:&mut Vec<PathBuf>,a:bool,b:bool,c:bool) {
        sources.push(PathBuf::from(format!("@e{}",a as u32|(b as u32)<<1|(c as u32)<<2)));
    }
    pub fn add_event_sources(sources:&mut Vec<PathBuf>,_:&Plan,a:bool,b:bool,c:bool) {
        sources.push(PathBuf::from(format!("@v{}",a as u32|(b as u32)<<1|(c as u32)<<2)));
    }
}
mod sharing {
    use super::*;
    pub fn command_refusal(_:&Plan,canvas:bool,origin:bool)->Option<(&'static str,&'static str)> {
        (ask(26,canvas as u32|(origin as u32)<<1)!=0).then_some(("command","refused"))
    }
    pub fn uses_share(_:&Plan)->bool { ask(27,0)!=0 }
    pub fn uses_open_url(_:&Plan)->bool { ask(28,0)!=0 }
}
#[derive(Clone,Copy)]
pub struct CanvasProduct {
    images: bool, field_events: bool, field_submit: bool, accessibility_hidden: bool,
    status_announcements: bool, authored_inert: bool, prompt_fields: bool,
    field_change: bool, field_keys: bool, hover: bool,
}

fn segment(context:u32,app:&str,mut sources:&mut Vec<PathBuf>)->Result<u64> {
    let cbit=|i:u32| context>>i&1!=0;
    let resident=cbit(0).then_some(());
    let standalone_drawers:Vec<()>=if cbit(2) {vec![()]} else {vec![]};
    let product=CanvasProduct{images:cbit(4),field_events:cbit(5),field_submit:cbit(11),accessibility_hidden:cbit(12),
        status_announcements:cbit(13),authored_inert:cbit(14),prompt_fields:cbit(15),field_change:cbit(16),field_keys:cbit(17),hover:cbit(18)};
    let canvas_product=cbit(3).then_some(&product);
    let origin=cbit(6).then_some(());
    let mut own=Selected{core:cbit(7),dynamic:cbit(1),date_picker:false,bar_menus:false,gestures:false};
    let development=cbit(8);
    let simulator=cbit(9);
    let vector_data=cbit(10).then(Vec::<u8>::new);
    let plan=Plan;
    let app_dir=Path::new("app");
    let bundle=PathBuf::from("bundle");
    let sdk=String::from("sdk");
    // FIXTURES
    // INIT
    let _:Option<()>=selected_inputs;
    let _:Option<()>=delivery_json;
    let _:Option<()>=auth;
    // CANVAS
    // BODY
    let flags=[vectors,sdui,images,image_control_hit,reloadable,accessibility,test_identifiers,
        visual_effects,snap,document_head,landmarks,colour_scopes,scheme,scene_admission,hrefs,
        owner.element_scroll,fold_env,viewport,search,bar_menus,nav_chrome,companion,dialog_commands,
        back_guards,alerts,captured,share,open_url,field_commands,field,keyboard_host,padded_fields,
        textarea,growing_textarea,field_policy,resident_submit,field_submit,accessibility_hidden,
        status_announcements,authored_inert,prompt_fields,field_change,field_keys,hover,field_input,
        gestures,layout_pan,gesture_commits,separator_keys,keys,native_interactions,native_hints,
        paragraphs,typography,every_row,dialogs.is_some(),own.date_picker==hosts.date_picker,
        own.bar_menus==bar_menus,own.gestures==gestures];
    Ok(flags.iter().enumerate().map(|(i,&f)|(f as u64)<<i).sum())
}

fn hex(s:&[u8])->String { s.iter().map(|b|format!("{b:02x}")).collect() }
fn main() {
    let count:u64=std::env::args().nth(1).unwrap().parse().unwrap();
    let apps:Vec<String>=std::env::args().skip(2).collect();
    let mut seed=0x5eed_f1a6u64;
    for case in 0..count {
        let r=next(&mut seed);
        // Bias the shape bits toward the paths real products take.
        let mut context=(next(&mut seed) as u32)&0x7ffff;
        if r%4==0 { context&=!0x48; }
        let sparse=[1,8,32][(case%3) as usize];
        if sparse>1 { context&=(next(&mut seed) as u32)&(next(&mut seed) as u32); }
        if sparse>8 { context&=next(&mut seed) as u32; }
        let app=&apps[(r>>8) as usize%apps.len()];
        LOG.with(|l| { let mut l=l.borrow_mut(); l.asked.clear(); l.seed=next(&mut seed); l.sparse=sparse; });
        let mut sources=vec![];
        let result=segment(context,app,&mut sources);
        let asked=LOG.with(|l| l.borrow().asked.iter().map(|(i,a,v)|format!("{i}:{a}:{v}")).collect::<Vec<_>>().join(","));
        let lines:String=sources.iter().map(|p|p.to_str().unwrap().to_string()+"\n").collect();
        let (status,flags)=match result { Ok(f)=>(0,f), Err(e) if e=="refused"=>(3,0), Err(_)=>(2,0) };
        println!("{case}\t{context}\t{}\t{asked}\t{}\t{status}\t{flags}",hex(app.as_bytes()),hex(lines.as_bytes()));
    }
}
