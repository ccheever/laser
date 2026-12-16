// The marked regions are original Rust from build.rs at the pin, from
// `let ordinary_resident` through publication::add_launch_sources. Every
// effect becomes one event: the SwiftHooks record (110) with one byte per
// boolean field in literal order, a numbered provider request, a source
// push (200), a registry append (202) or a file write (203) whose bytes
// are the path, a newline and the content. Text a provider returns is
// named "\x01q<request>" or "\x01q<request>.<part>"; the header and
// registry under construction are "\x01header" and "\x01registry".
#![allow(dead_code,unused_variables,unused_assignments,unused_mut,unused_imports,non_snake_case,unreachable_code,unused_parens)]
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path,PathBuf};
type Result<T> = std::result::Result<T,String>;

struct Log { events: Vec<(u32,u32,Vec<u8>,u32)>, seed: u64, mode: u64 }
thread_local!{ static LOG: RefCell<Log> = RefCell::new(Log{events:vec![],seed:0,mode:0}); }
fn next(seed:&mut u64)->u64 {
    *seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    *seed>>33
}
// Fallible effects fail one time in 32. Mode 2 never fails.
fn answer(id:u32,r:u64,fallible:bool)->u32 {
    let fail=if fallible && r%32==0 {0x8000_0000} else {0};
    let r=(r/32) as u32;
    match id {
        110|200|202|137|143|159 => 0,
        146|148|203 => fail,
        151|152|157|162|163|166 => fail|(r&1),
        _ => r&1,
    }
}
fn event(id:u32,args:u32,payload:&[u8])->u32 {
    LOG.with(|l| {
        let mut l=l.borrow_mut();
        let r=next(&mut l.seed);
        // Modes 1 and 3 answer zero all but one time in 8 or 32.
        let a=match l.mode {
            1 if r%8!=0 => 0,
            3 if r%32!=0 => 0,
            2 => answer(id,r/64,false),
            _ => answer(id,r/64,true),
        };
        l.events.push((id,args,payload.to_vec(),a));
        a
    })
}
fn ask(id:u32,args:u32)->u32 { event(id,args,b"") }
fn ordinal()->usize { LOG.with(|l| l.borrow().events.len()) }
fn bit(a:u32,i:u32)->bool { a>>i&1!=0 }
fn bits(v:&[bool])->u32 { v.iter().enumerate().map(|(i,&b)|(b as u32)<<i).sum() }
fn failed(a:u32)->bool { a>>31!=0 }
fn root()->PathBuf { PathBuf::new() }
fn named(n:usize)->String { format!("\u{1}q{n}") }
fn exists(p:&Path)->bool { event(153,0,p.to_str().unwrap().as_bytes())!=0 }

pub struct Sink(u32);
impl<T:AsRef<str>> std::ops::AddAssign<T> for Sink {
    fn add_assign(&mut self,s:T) { event(self.0,0,s.as_ref().as_bytes()); }
}
pub trait Content { fn text(&self)->String; }
impl Content for Sink { fn text(&self)->String { if self.0==201 {"\u{1}header".into()} else {"\u{1}registry".into()} } }
impl Content for String { fn text(&self)->String { self.clone() } }
impl Content for &str { fn text(&self)->String { self.to_string() } }
pub struct Sources;
impl Sources {
    fn push(&mut self,p:PathBuf) { event(200,0,p.to_str().unwrap().as_bytes()); }
    fn extend<const N:usize>(&mut self,ps:[PathBuf;N]) { for p in ps { self.push(p) } }
}
mod fs {
    use super::*;
    pub fn write<P:AsRef<Path>,C:Content>(path:P,content:C)->std::io::Result<()> {
        let payload=format!("{}\n{}",path.as_ref().to_str().unwrap(),content.text());
        if failed(event(203,0,payload.as_bytes())) { Err(std::io::Error::other("write")) } else { Ok(()) }
    }
    pub fn remove_file(path:&Path)->std::io::Result<()> { event(154,0,path.to_str().unwrap().as_bytes()); Ok(()) }
}

pub struct Plan { pub fetches: Vec<()>, pub route_splits: Vec<()> }
pub struct Map;
impl Map {
    pub fn development_table(&self,_:&[u8],at:&Path)->Result<String> {
        let n=ordinal();
        if failed(ask(146,(at==Path::new("app")) as u32)) { return Err("sites".into()) }
        Ok(named(n))
    }
    pub fn selection_table(&self,_:&[u8],_:&Path)->Result<String> {
        let n=ordinal();
        if failed(ask(148,0)) { return Err("selections".into()) }
        Ok(named(n))
    }
}
mod exact_schema {
    pub enum PropId { ContextPopover }
}
mod selection {
    use super::*;
    pub fn spring_links(_:&Plan)->bool { ask(120,0)!=0 }
    pub fn drag_links(_:&Plan)->bool { ask(121,0)!=0 }
    pub fn local_drops(_:&Plan)->bool { ask(122,0)!=0 }
    pub fn native_property(_:&Plan,_:&[exact_schema::PropId])->bool { ask(132,0)!=0 }
    pub fn pinned_headers(_:&Plan)->bool { ask(134,0)!=0 }
    pub fn drag_assets(_:&Plan)->bool { ask(150,0)!=0 }
}
mod images {
    use super::*;
    pub fn uses_edges(_:&Plan)->bool { ask(123,0)!=0 }
    pub fn uses_symbol_paint(_:&Plan)->bool { ask(124,0)!=0 }
    pub fn refresh_assets(_:&Path,_:&Path,any:bool)->Result<()> {
        if failed(ask(151,any as u32)) { Err("assets".into()) } else { Ok(()) }
    }
    #[derive(Default,Clone,Copy)]
    pub struct ImageEvents { pub any: bool }
    impl ImageEvents { pub fn any(self)->bool { self.any } }
}
mod origin {
    pub struct Origin { pub account: Option<String> }
}
#[derive(Default)]
pub struct DeliveryHooks;
mod delivery {
    use super::*;
    pub fn hooks(json:&Option<Vec<u8>>,origin:&Option<origin::Origin>,probe:Option<()>)->DeliveryHooks {
        ask(126,bits(&[json.is_some(),origin.is_some(),origin.as_ref().is_some_and(|o|o.account.is_some()),probe.is_some()]));
        DeliveryHooks
    }
    pub fn stage_bundle_assets(_:&Path,_:&Path,json:Option<&[u8]>,origin:Option<&origin::Origin>,_:&[u8],ibex:bool)->Result<()> {
        let a=ask(157,bits(&[json.is_some(),origin.is_some(),origin.is_some_and(|o|o.account.is_some()),ibex]));
        if failed(a) { Err("delivery".into()) } else { Ok(()) }
    }
}
mod auth {
    use super::*;
    pub fn hooks(_:&str)->String { ask(127,0); String::new() }
}
#[derive(Default)]
pub struct Owner;
mod captured_inputs {
    #[derive(Clone,Copy)]
    pub struct CapturedInputs { pub clock: bool, pub shown: bool }
    impl CapturedInputs {
        pub fn prefix(self)->&'static str {
            ["\u{1}p0","\u{1}p1","\u{1}p2","\u{1}p3"][self.clock as usize|(self.shown as usize)<<1]
        }
    }
}
use captured_inputs::CapturedInputs;
mod swift_hooks {
    use super::*;
    // RECORD
    impl SwiftHooks {
        pub fn configure_window_hosts(&mut self,_:&Plan,navigation:bool,in_app:bool,styled:bool,development:bool,dynamic_core:bool) {
            event(110,0,&self.record());
            ask(128,bits(&[navigation,in_app,styled,development,dynamic_core]));
        }
        pub fn has_acceptance(&self)->bool { ask(129,0)!=0 }
        pub fn select_header_search(&mut self,search:bool,_:&mut Sources) { ask(130,search as u32); }
        pub fn select_chrome_badges(&mut self,chrome:bool,_:&mut Sources) { ask(131,chrome as u32); }
        pub fn emit(&self,_:&mut Sink) { ask(135,self.pinned_headers as u32); }
        pub fn select_foreground_blur(&mut self,_:&Plan,reloadable:bool,_:&mut Sink,_:&mut Sources) { ask(138,reloadable as u32); }
    }
    pub mod window_hooks {
        use super::*;
        pub fn select_menus(_:&mut Sink,_:&mut Sources,chrome:bool,menus:bool,popover:bool,images:bool) {
            ask(133,bits(&[chrome,menus,popover,images]));
        }
    }
    pub fn launch_hooks(marks:bool,audit:bool,transport:bool,observation:bool,observed:bool)->String {
        let n=ordinal();
        ask(143,bits(&[marks,audit,transport,observation,observed]));
        named(n)
    }
    pub fn attach_navigation_hosts(navigation:bool,splits:bool,development:bool,_:&Path,_:&mut Sources) {
        ask(164,bits(&[navigation,splits,development]));
    }
    pub fn attach_development_sources(resident:bool,acceptance:bool,development:bool,notes:bool,_:&str,_:&Path,_:&mut Sources) {
        ask(165,bits(&[resident,acceptance,development,notes]));
    }
}
pub struct Packages { pub calls: bool }
pub struct Selected { core: bool, tier2: bool, pub packages: Packages, pub clipboard_writer: bool }
impl Selected {
    fn is_core(&self)->bool { self.core }
    fn is_tier2(&self)->bool { self.tier2 }
    fn has_tier2_stress_lab(&self)->bool { ask(125,0)!=0 }
    fn select_haptic_commands(&mut self,_:&Plan,_:&swift_hooks::SwiftHooks)->bool { ask(136,0)!=0 }
}
mod haptics {
    use super::*;
    pub fn action_prefix(origin:Option<&origin::Origin>,inputs:Option<CapturedInputs>,worker:bool)->&'static str {
        let n=ordinal();
        ask(137,bits(&[origin.is_some(),origin.is_some_and(|o|o.account.is_some()),inputs.is_some(),
            inputs.is_some_and(|s|s.clock),inputs.is_some_and(|s|s.shown),worker]));
        Box::leak(named(n).into_boxed_str())
    }
    pub fn link_press(_:&Plan,universal:bool,_:&mut Sink,_:&mut Sources)->bool { ask(140,universal as u32)!=0 }
    pub struct Patterns;
    impl Patterns {
        pub fn link(&self,actions:Option<&str>,cues:bool,_:&mut Sink,_:&mut Sink,_:&mut Sources) {
            event(141,bits(&[actions.is_some(),cues]),actions.unwrap_or("").as_bytes());
        }
        pub fn stage(&self,_:&Path)->Result<()> {
            if failed(ask(152,0)) { Err("haptics".into()) } else { Ok(()) }
        }
    }
}
mod clipboard {
    use super::*;
    pub fn link(prefix:&str,_:&mut Sink,_:&mut Sink,_:&mut Sources) { event(139,0,prefix.as_bytes()); }
}
mod account_origin {
    use super::*;
    pub fn transport(transport:bool,origin:Option<&origin::Origin>)->bool {
        ask(142,bits(&[transport,origin.is_some(),origin.is_some_and(|o|o.account.is_some())]))!=0
    }
}
mod exact_apple_stamp {
    pub mod plist {
        use super::super::*;
        pub fn serialize_custom_font_stacks(_:&Plan)->Option<String> {
            let n=ordinal();
            (ask(155,0)!=0).then(|| named(n))
        }
    }
}
mod scene_headers {
    use super::*;
    pub fn scene_headers(a:bool,b:bool,c:bool,d:bool,e:bool,f:bool)->(String,String) {
        let n=ordinal();
        ask(159,bits(&[a,b,c,d,e,f]));
        (format!("\u{1}q{n}.0"),format!("\u{1}q{n}.1"))
    }
}
mod motion {
    use super::*;
    pub fn emit_wire_sources(_:&Path,tier2:bool,shadow:bool,motion:bool,_:&mut Sources)->Result<()> {
        if failed(ask(162,bits(&[tier2,shadow,motion]))) { Err("motion".into()) } else { Ok(()) }
    }
}
mod transport {
    use super::*;
    pub fn select(_:&Plan,_:&Path,_:&Path,_:&str,development:bool,prefix:Option<&str>,dynamic_core:bool,_:&mut Sources)->Result<()> {
        let code=match prefix { None=>0, Some("exact_worker_")=>1, Some(p)=>2+p.as_bytes()[2] as u32-48 };
        if failed(ask(163,bits(&[development,dynamic_core])|code<<2)) { Err("transport".into()) } else { Ok(()) }
    }
}
mod publication {
    use super::*;
    pub fn add_launch_sources(_:&mut Sources,_:&Path,_:(),marks:bool,audit:Option<&str>)->Result<()> {
        if failed(ask(166,bits(&[marks,audit.is_some()]))) { Err("launch".into()) } else { Ok(()) }
    }
}
#[derive(Clone,Copy)]
pub struct Kind(bool);
impl Kind { fn draws(self)->bool { self.0 } }
pub struct CanvasProduct { pub clock: bool, pub fixture: bool }
#[derive(PartialEq)]
pub enum BuildAction { LinkScrollOnlyAutomationSeed, LinkWithLaunchAudit(&'static str), LinkImageFieldProbe, Other }
pub struct Hosts { pub app_fonts: Vec<String> }

// Inputs: the lattice context, flags and host word, the assembly result
// word and its second input word (0 worlds, 1 tier 2, 2 probe, 3 image
// field probe action, 4 account, 7 image events), and a third word: 0 the
// resident kind draws, 1 Canvas clock, 2 Canvas fixture, 3 package calls,
// 4 clipboard writer, 5 transport, 6 app fonts, 7 plan fetches, 8 route
// splits, 9..10 action (1 scroll-only seed, 2 launch audit), 11 compiled.
fn segment(context:u32,flags:u64,host:u32,assembled:u64,more:u32,extra:u32,app:&str)->Result<u64> {
    let cbit=|i:u32| context>>i&1!=0;
    let mbit=|i:u32| more>>i&1!=0;
    let xbit=|i:u32| extra>>i&1!=0;
    let f=|i:u32| flags>>i&1!=0;
    let h=|i:u32| host>>i&1!=0;
    let g=|i:u32| assembled>>i&1!=0;
    let resident=cbit(0).then_some(((),(),Kind(xbit(0))));
    let dynamic_core=cbit(1);
    let canvas=cbit(3);
    let product=CanvasProduct{clock:xbit(1),fixture:xbit(2)};
    let canvas_product=canvas.then_some(&product);
    let canvas_field_events=canvas&&cbit(5);
    let origin=cbit(6).then(|| origin::Origin{account:mbit(4).then(String::new)});
    let mut own=Selected{core:cbit(7),tier2:mbit(1),packages:Packages{calls:xbit(3)},clipboard_writer:xbit(4)};
    let development=cbit(8);
    let simulator=cbit(9);
    let mut app_worlds:BTreeMap<String,()>=BTreeMap::new();
    if mbit(0) { app_worlds.insert("world".into(),()); }
    let contact_surfaces:Vec<String>=vec![];
    let probe=mbit(2).then_some(());
    let action=match extra>>9&3 {
        1=>BuildAction::LinkScrollOnlyAutomationSeed,
        2=>BuildAction::LinkWithLaunchAudit("audit"),
        _=>if mbit(3) {BuildAction::LinkImageFieldProbe} else {BuildAction::Other},
    };
    let audit_launch = match action {
        BuildAction::LinkWithLaunchAudit(source) => Some(source),
        _ => None,
    };
    let transport=xbit(5);
    let plan=Plan{fetches:if xbit(7) {vec![()]} else {vec![]},route_splits:if xbit(8) {vec![()]} else {vec![]}};
    let map=Map;
    let bytes:Vec<u8>=vec![];
    let app_dir=Path::new("app");
    let bundle=PathBuf::from("@bundle");
    let out=PathBuf::from("@out");
    let sdk=PathBuf::from("sdk");
    let triple="triple";
    let options=();
    let owner=Owner;
    let image_events=images::ImageEvents{any:mbit(7)};
    let hosts=Hosts{app_fonts:if xbit(6) {vec!["font".into()]} else {vec![]}};
    let haptics=haptics::Patterns;
    let (video,native_views,select_control,slider,switch_control,date_picker,material,box_shadow,
        uses_transform,transform,scroll_edge,refresh,motion,native_tab_bar,custom_fonts)=(h(0),h(1),h(2),
        h(3),h(4),h(5),h(6),h(7),h(8),h(9),h(10),h(11),h(12),h(13),h(14));
    let mut header=Sink(201);
    let mut registry=Sink(202);
    let mut sources=Sources;
    // FIXTURES
    let (vectors,sdui,images,reloadable,accessibility,test_identifiers,visual_effects,snap,document_head,
        colour_scopes,scene_admission,hrefs,fold_env,viewport,search,bar_menus,nav_chrome,companion,
        alerts,field,padded_fields,textarea,growing_textarea,field_keys,hover,field_input,gestures,
        layout_pan,gesture_commits,native_hints,typography)=(f(0),f(1),f(2),f(4),f(5),f(6),f(7),f(8),
        f(9),f(11),f(13),f(14),f(16),f(17),f(18),f(19),f(20),f(21),f(24),f(29),f(31),f(32),f(33),
        f(42),f(43),f(44),f(45),f(46),f(47),f(51),f(53));
    let (navigation,appearance,box_paint,text_styles,reports,scroll,clock,worker_engine,heading,button,
        scroll_touch,ibex_carrier,row_raster,image_accessibility_acceptance)=(g(0),g(2),g(3),g(5),g(8),
        g(9),g(10),g(12),g(14),g(15),g(16),g(17),g(18),g(22));
    let selected_inputs=g(32).then_some(CapturedInputs{clock:g(33),shown:g(34)});
    let delivery_json:Option<Vec<u8>>=g(19).then(Vec::new);
    let auth:Option<String>=g(20).then(String::new);
    let mut has_acceptance=false;
    let mut launch_marks=false;
    let mut result=0u64;
    if xbit(11) {
        // BODY
        result=bits(&[has_acceptance,launch_marks,transport,launch_transport,haptic_commands,
            press_feedback,hooks.pinned_headers]) as u64;
    // TAIL
    Ok(result|(launch_marks as u64)<<1|(has_acceptance as u64))
}

fn hex(s:&[u8])->String { s.iter().map(|b|format!("{b:02x}")).collect() }
fn main() {
    let count:u64=std::env::args().nth(1).unwrap().parse().unwrap();
    let apps:Vec<String>=std::env::args().skip(2).collect();
    let mut seed=0x57a6_1e5eu64;
    for case in 0..count {
        let r=next(&mut seed);
        let mut context=(next(&mut seed) as u32)&0x7ffff;
        if r%4!=0 { context&=!0x48; }
        let mut more=(next(&mut seed) as u32)&0x9f;
        let mut extra=(next(&mut seed) as u32)&0x7ff|0x800;
        // One build in sixteen is not compiled. An action is exclusive.
        if r>>4&15==0 { extra&=!0x800; }
        if extra>>9&3==3 { extra&=!0x600; }
        if extra>>9&3!=0 { more&=!8; }
        let mut flags=next(&mut seed)<<31^next(&mut seed);
        let mut host=(next(&mut seed) as u32)&0x7fff;
        let mut assembled=(next(&mut seed)<<31^next(&mut seed))&0x7f_007f_ffff;
        if assembled>>32&1==0 { assembled&=!(3<<33); }
        let mode=case%4;
        match mode {
            1 => { flags&=next(&mut seed)<<31^next(&mut seed); host&=next(&mut seed) as u32; context&=next(&mut seed) as u32;
                   assembled&=next(&mut seed)<<31^next(&mut seed); extra&=next(&mut seed) as u32|0x800; }
            3 => { flags&=(next(&mut seed)<<31^next(&mut seed))&next(&mut seed); host&=next(&mut seed) as u32;
                   context&=(next(&mut seed) as u32)&(next(&mut seed) as u32); assembled&=next(&mut seed)&next(&mut seed);
                   extra&=(next(&mut seed) as u32)&(next(&mut seed) as u32)|0x800; }
            _ => {}
        }
        if assembled>>32&1==0 { assembled&=!(3<<33); }
        let app=&apps[(r>>8) as usize%apps.len()];
        LOG.with(|l| { let mut l=l.borrow_mut(); l.events.clear(); l.seed=next(&mut seed); l.mode=mode; });
        let result=segment(context,flags,host,assembled,more,extra,app);
        let events=LOG.with(|l| l.borrow().events.iter().map(|(i,a,p,v)|format!("{i}:{a}:{}:{v}",hex(p))).collect::<Vec<_>>().join(","));
        let (status,word)=match result { Ok(w)=>(0,w), Err(_)=>(2,0) };
        println!("{case}\t{context}\t{flags}\t{host}\t{assembled}\t{more}\t{extra}\t{}\t{events}\t{status}\t{word}",hex(app.as_bytes()));
    }
}
