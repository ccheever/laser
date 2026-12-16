// The marked region is original Rust from build.rs at the pin, from the
// registry selection to TestIdentifiers. Every effect becomes one event:
// a numbered provider request, or a source push (200), header append
// (201) or registry append (202) with its bytes. Text a provider returns
// is appended as "\x01q<request>" or "\x01q<request>.<part>".
#![allow(dead_code,unused_variables,unused_assignments,unused_mut,unused_imports,non_snake_case,unreachable_code)]
use std::cell::RefCell;
use std::path::{Path,PathBuf};
type Result<T> = std::result::Result<T,String>;

struct Log { events: Vec<(u32,u32,Vec<u8>,u32)>, seed: u64, mode: u64 }
thread_local!{ static LOG: RefCell<Log> = RefCell::new(Log{events:vec![],seed:0,mode:0}); }
fn next(seed:&mut u64)->u64 {
    *seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    *seed>>33
}
// Fallible providers fail one time in sixteen. Shapes follow each answer.
fn answer(id:u32,r:u64)->u32 {
    let fail=if r%16==0 {0x8000_0000} else {0};
    let r=(r/16) as u32;
    match id {
        200|201|202 => 0,
        60|62|85|86|87|104|107|108 => fail|(r&1),
        63 => fail,
        69 => fail|(r&3),
        73 => if r&1==0 {0} else {r&7},
        84 => r%3,
        105 => r&3,
        _ => r&1,
    }
}
fn event(id:u32,args:u32,payload:&[u8])->u32 {
    LOG.with(|l| {
        let mut l=l.borrow_mut();
        let r=next(&mut l.seed);
        // Mode 1 and 3 answer zero all but one time in 8 or 32. Mode 2
        // enables the worker and captured inputs and never fails.
        let a=match l.mode {
            1 if r%8!=0 => 0,
            3 if r%32!=0 => 0,
            2 => match id { 75=>1, 73=>1|((r as u32>>4)&6), _ if r%16!=0=>0, _=>answer(id,(r/64)*16+1) },
            _ => answer(id,r/64),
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

pub struct Sink(u32);
impl<T:AsRef<str>> std::ops::AddAssign<T> for Sink {
    fn add_assign(&mut self,s:T) { event(self.0,0,s.as_ref().as_bytes()); }
}
pub struct Sources;
impl Sources {
    fn push(&mut self,p:PathBuf) { event(200,0,p.to_str().unwrap().as_bytes()); }
    fn extend<const N:usize>(&mut self,ps:[PathBuf;N]) { for p in ps { self.push(p) } }
}
fn returned(n:usize,part:&str)->Sink {
    let mut s=Sink(0);
    s.0=if part=="0" {201} else {202};
    s+=format!("\u{1}q{n}.{part}");
    s
}

pub struct Plan;
pub struct Manifest;
mod exact_plan {
    #[derive(Clone,Copy,PartialEq)]
    pub enum EventKind { Change, Key, Input, Hover, Focus, Blur }
}
pub struct Links { pub requests: Option<()>, pub transport: Option<()> }
mod selection {
    use super::*;
    pub fn swift_origin_registry(_:&[u8])->Result<((Sink,Sink),bool)> {
        let n=ordinal();
        let a=ask(60,0);
        if failed(a) { return Err("origin registry".into()) }
        Ok(((returned(n,"0"),returned(n,"1")),a&1!=0))
    }
    pub fn reports(_:&Plan)->bool { ask(61,0)!=0 }
    pub fn appearance(_:&Plan)->bool { ask(65,0)!=0 }
    pub fn emits_paint(_:&Plan)->bool { ask(66,0)!=0 }
    pub fn text_styles(_:&Plan)->bool { ask(67,0)!=0 }
    pub fn required_links(_:&[u8])->Result<Links> {
        let a=ask(69,0);
        if failed(a) { return Err("links".into()) }
        Ok(Links{requests:bit(a,0).then_some(()),transport:bit(a,1).then_some(())})
    }
    pub fn native(_:&Plan,name:&str)->bool {
        ask(match name {"Scroll"=>71,"Button"=>93,"Pressable"=>94,_=>unreachable!()},0)!=0
    }
    pub fn clock(_:&Plan)->bool { ask(72,0)!=0 }
    pub fn native_hints(_:&Plan)->bool { ask(48,0)!=0 }
    pub fn requires_label_breaks(_:&Plan)->bool { ask(78,0)!=0 }
    pub fn heading(_:&Plan)->bool { ask(92,0)!=0 }
    pub fn field_completion(_:&Plan)->bool { ask(96,0)!=0 }
    pub fn autofocus(_:&Plan)->bool { ask(97,0)!=0 }
    pub fn secure_field_text(_:&Plan)->bool { ask(98,0)!=0 }
}
mod prebuilt {
    use super::*;
    pub fn registry(every_row:bool,lists:bool,_:&[u8])->Result<((Sink,Sink),bool)> {
        let n=ordinal();
        let a=ask(62,bits(&[every_row,lists]));
        if failed(a) { return Err("registry".into()) }
        Ok(((returned(n,"0"),returned(n,"1")),a&1!=0))
    }
}
mod publication {
    use super::*;
    pub fn supports_multiple_scenes(_:&Plan)->bool { ask(64,0)!=0 }
}
pub struct Packages;
impl Packages { pub fn selected(&self)->bool { ask(76,0)!=0 } }
pub struct Selected { core: bool, tier2: bool, pub packages: Packages }
impl Selected {
    fn is_core(&self)->bool { self.core }
    fn is_tier2(&self)->bool { self.tier2 }
    fn register(&mut self,_:&Plan,router:bool,images:bool,hints:bool,scene:bool,_:&mut Sink,_:&mut Sink)->Result<()> {
        if failed(ask(63,bits(&[router,images,hints,scene]))) { Err("register".into()) } else { Ok(()) }
    }
    fn emit_image_sizes(&self,images:bool,selected:Option<captured_inputs::CapturedInputs>,worker:bool,_:&mut Sink,_:&mut Sink) {
        ask(79,bits(&[images,selected.is_some(),selected.is_some_and(|s|s.clock),selected.is_some_and(|s|s.shown),worker]));
    }
    fn set_ibex_carrier(&mut self,b:bool) { ask(106,b as u32); }
}
mod swift_link {
    use super::*;
    pub fn text_sources(_:&mut Sources,text_styles:bool,typography:bool,_:&Plan,reloadable:bool) {
        ask(68,bits(&[text_styles,typography,reloadable]));
    }
}
mod swift_hooks {
    use super::*;
    pub const WORKER_ENGINE_C_HEADER:&str="\u{1}WORKER_ENGINE_C_HEADER";
    pub fn worker_engine_enabled(reports:bool,uses_transform:bool,clock:bool,own_core:bool,text_styles:bool,
        navigation:bool,native_hints:bool,field:bool,ibex:bool,tier2:bool,worlds:bool,development:bool,
        simulator:bool,_:&Path)->bool {
        ask(75,bits(&[reports,uses_transform,clock,own_core,text_styles,navigation,native_hints,field,
            ibex,tier2,worlds,development,simulator]))!=0
    }
    pub fn create_app_session(create:&str,measure:&str,resident:bool)->String {
        let n=ordinal();
        event(91,resident as u32,format!("{create}\n{measure}").as_bytes());
        format!("\u{1}q{n}")
    }
    pub fn attach_optional_bridges(_:&Path,(a,b,c,d,e):(bool,bool,bool,bool,bool),_:&Path,_:&mut Sink,_:&mut Sources)->(bool,bool) {
        let r=ask(105,bits(&[a,b,c,d,e]));
        (bit(r,0),bit(r,1))
    }
}
mod captured_inputs {
    use super::*;
    #[derive(Clone,Copy,Debug)]
    pub struct CapturedInputs { pub clock: bool, pub shown: bool }
    pub struct LinkSelection {
        pub native: bool, pub reports: bool, pub development: bool, pub inspect: bool, pub companion: bool,
        pub accessible: bool, pub navigation: bool, pub core_in_app: bool, pub styled: bool, pub worker: bool,
    }
    impl CapturedInputs {
        pub fn for_plan(_:&Plan,clock:bool,scroll:bool,companion:bool,dialogs:bool)->Option<Self> {
            let a=ask(73,bits(&[clock,scroll,companion,dialogs]));
            bit(a,0).then_some(CapturedInputs{clock:bit(a,1),shown:bit(a,2)})
        }
        fn sel(self)->[bool;2] { [self.clock,self.shown] }
        pub fn emit_worlds(self,_:&mut Sink,_:&mut Sink) { ask(80,bits(&self.sel())); }
        pub fn emit(self,_:&mut Sink,_:&mut Sink,l:LinkSelection) {
            let [c,s]=self.sel();
            ask(81,bits(&[c,s,l.native,l.reports,l.development,l.inspect,l.companion,l.accessible,
                l.navigation,l.core_in_app,l.styled,l.worker]));
        }
        pub fn emit_identifiers(self,_:&mut Sink,_:&mut Sink,worker:bool) {
            let [c,s]=self.sel();
            ask(83,bits(&[c,s,worker]));
        }
    }
    #[derive(Clone,Copy)]
    pub struct DialogEntries { pub commands: bool, pub guards: bool }
    impl DialogEntries {
        pub fn emit(self,create:&mut String,_:&mut Sink,_:&mut Sink) {
            let a=event(84,0,create.as_bytes());
            create.push_str(["","_dialogs","_back_guards"][a as usize]);
        }
    }
    pub struct FieldEntries {
        pub origin: Option<&'static str>, pub canvas: bool, pub selected: Option<CapturedInputs>,
        pub companion: bool, pub submit: bool, pub completion: bool, pub commands: bool,
        pub autofocus: bool, pub image_queue_probe: bool, pub secure: bool, pub shown: bool,
    }
    pub fn emit_field_entries(_:&mut Sources,_:&mut Sink,_:&mut Sink,f:FieldEntries) {
        let o=match f.origin { None=>0, Some("exact_origin_view_")=>1, Some(_)=>2 };
        ask(99,o|bits(&[f.canvas,f.selected.is_some(),f.selected.is_some_and(|s|s.clock),
            f.selected.is_some_and(|s|s.shown),f.companion,f.submit,f.completion,f.commands,f.autofocus,
            f.image_queue_probe,f.secure,f.shown])<<2);
    }
    pub fn emit_installers(_:&mut Sink,_:&mut Sink,canvas:bool,resident:bool,s:[bool;5]) {
        ask(103,bits(&[canvas,resident,s[0],s[1],s[2],s[3],s[4]]));
    }
}
mod origin_product {
    use super::*;
    pub fn identifiers(_:&mut Sink,_:&mut Sink) { ask(82,0); }
    pub fn startup(_:&mut Sink,_:&mut Sink,_:&mut Sources,simulator:bool,clock:bool,probe:Option<()>,account:Option<&str>) {
        ask(90,bits(&[simulator,clock,probe.is_some(),account.is_some()]));
    }
}
mod origin {
    pub struct Origin { pub envelope: Vec<u8>, pub account: Option<String> }
    impl Origin {
        pub fn view_prefix(&self)->&'static str {
            match self.account { Some(_)=>"exact_account_view_", None=>"exact_origin_view_" }
        }
    }
}
fn ibc_file(_:&Path)->bool { ask(74,0)!=0 }
use captured_inputs::CapturedInputs;
// PREFIX
fn list_fixtures(_:&Path)->Result<String> {
    if failed(ask(85,0)) { Err("fixtures".into()) } else { Ok(String::new()) }
}
mod fs {
    use super::*;
    pub fn write(path:PathBuf,content:impl AsRef<str>)->std::io::Result<()> {
        let content=content.as_ref();
        let a=if path.ends_with("fixtures.json") {ask(86,0)} else {ask(104,(content=="\u{1}scene_images") as u32)};
        if failed(a) { Err(std::io::Error::other("write")) } else { Ok(()) }
    }
}
mod exact_scene_images { pub const ACCESSIBILITY_SWIFT:&str="\u{1}scene_images"; }
mod exact_scene { pub const ACCESSIBILITY_SWIFT:&str="\u{1}scene"; }
mod images {
    use super::*;
    pub fn image_api()->Result<(String,String)> {
        let n=ordinal();
        if failed(ask(87,0)) { return Err("image api".into()) }
        Ok((format!("\u{1}q{n}.0"),format!("\u{1}q{n}.1")))
    }
    pub fn attach_sources(_:&mut Sources,load:bool) { ask(88,load as u32); }
    #[derive(Clone,Copy)]
    pub struct ImageEvents { pub any: bool }
    impl ImageEvents { pub fn any(self)->bool { self.any } }
}
mod sharing {
    use super::*;
    pub struct Commands { pub field_drain: bool, pub share: bool, pub reveal: bool, pub scheme: bool, pub open_url: bool }
    pub fn emit(s:Option<captured_inputs::CapturedInputs>,c:Commands,_:&mut Sources,_:&mut Sink,_:&mut Sink) {
        ask(95,bits(&[s.is_some(),s.is_some_and(|s|s.clock),s.is_some_and(|s|s.shown),c.field_drain,c.share,c.reveal,c.scheme,c.open_url]));
    }
}
mod delivery {
    use super::*;
    pub fn prepare(_:&Path,_:&mut Sink,_:&mut Sources)->Result<Option<Vec<u8>>> {
        let a=ask(107,0);
        if failed(a) { Err("delivery".into()) } else { Ok(bit(a,0).then(Vec::new)) }
    }
}
mod auth {
    use super::*;
    pub fn prepare(_:&Manifest,_:&mut Sink,_:&mut Sources)->Result<Option<String>> {
        let a=ask(108,0);
        if failed(a) { Err("auth".into()) } else { Ok(bit(a,0).then(String::new)) }
    }
}
pub struct CanvasProduct { pub secure_field: bool }
impl CanvasProduct {
    pub fn emit_clock(&self,_:&mut Sink,_:&mut Sink) { ask(89,0); }
}
#[derive(PartialEq)]
pub enum BuildAction { LinkImageFieldProbe, Other }
pub struct Owner { pub enabled: bool, pub element_scroll: bool }
pub struct Hosts { pub material: bool }

// Inputs: the context word of the lattice, its 56 flags, the host answer
// and a second word: 0 worlds, 1 tier 2, 2 probe, 3 image field probe
// action, 4 account, 5 Canvas secure field, 6 owner enabled, 7 image events.
fn segment(context:u32,more:u32,flags:u64,host:u32,app:&str)->Result<u64> {
    let cbit=|i:u32| context>>i&1!=0;
    let mbit=|i:u32| more>>i&1!=0;
    let f=|i:u32| flags>>i&1!=0;
    let h=|i:u32| host>>i&1!=0;
    let resident=cbit(0).then_some(());
    let dynamic_core=cbit(1);
    let canvas=cbit(3);
    let product=CanvasProduct{secure_field:mbit(5)};
    let canvas_product=canvas.then_some(&product);
    let canvas_field_events=canvas&&cbit(5);
    let origin=cbit(6).then(|| origin::Origin{envelope:vec![],account:mbit(4).then(String::new)});
    let mut own=Selected{core:cbit(7),tier2:mbit(1),packages:Packages};
    let development=cbit(8);
    let simulator=cbit(9);
    let app_worlds:Vec<()>=if mbit(0) {vec![()]} else {vec![]};
    let probe=mbit(2).then_some(());
    let action=if mbit(3) {BuildAction::LinkImageFieldProbe} else {BuildAction::Other};
    let plan=Plan;
    let bytes:Vec<u8>=vec![];
    let manifest=Manifest;
    let app_dir=Path::new("app");
    let bundle=PathBuf::from("bundle");
    let out=PathBuf::from("@out");
    let owner=Owner{enabled:mbit(6),element_scroll:f(15)};
    let image_events=images::ImageEvents{any:mbit(7)};
    let hosts=Hosts{material:h(6)};
    let (video,select_control,slider,switch_control,date_picker,material,box_shadow,uses_transform,
        transform,scroll_edge,refresh,motion,native_tab_bar)=(h(0),h(2),h(3),h(4),h(5),h(6),h(7),h(8),
        h(9),h(10),h(11),h(12),h(13));
    let mut sources=Sources;
    // FIXTURES
    let (mut navigation,mut appearance,mut heading,mut button,mut field,mut scroll,mut reports,mut clock,
        mut text_styles,mut images,mut accessibility)=(false,false,false,false,f(29),false,false,false,false,f(2),f(5));
    let (mut multiple_scenes,mut box_paint,mut routed_paint,mut request_catalogue,mut image_reports,
        mut input_catalogue,mut ibex_carrier)=(false,false,false,false,false,false,false);
    let mut selected_inputs:Option<captured_inputs::CapturedInputs>=None;
    let mut delivery_json:Option<Vec<u8>>=None;
    let mut auth:Option<String>=None;
    let (test_identifiers,colour_scopes,scene_admission,hrefs,fold_env,viewport,search,bar_menus,
        nav_chrome,companion,alerts,share,open_url,field_commands,field_policy,resident_submit,
        field_submit,authored_inert,field_keys,hover,gestures,layout_pan,gesture_commits,keys,
        native_hints,paragraphs,every_row,reloadable,visual_effects,snap,scheme)=(f(6),f(11),f(13),
        f(14),f(16),f(17),f(18),f(19),f(20),f(21),f(24),f(26),f(27),f(28),f(34),f(35),f(36),f(39),
        f(42),f(43),f(45),f(46),f(47),f(49),f(51),f(52),f(54),f(4),f(7),f(8),f(12));
    let mut typography=f(53);
    let dialogs=f(55).then_some(captured_inputs::DialogEntries{commands:f(22),guards:f(23)});
    // BODY
    let selected=selected_inputs.map_or(0,|s| 1|(s.clock as u64)<<1|(s.shown as u64)<<2);
    let out=[navigation,multiple_scenes,appearance,box_paint,routed_paint,text_styles,typography,
        request_catalogue,reports,scroll,clock,image_reports,worker_engine,input_catalogue,heading,
        button,scroll_touch,ibex_carrier,row_raster,delivery_json.is_some(),auth.is_some(),plan_paints,
        image_accessibility_acceptance];
    Ok(out.iter().enumerate().map(|(i,&b)|(b as u64)<<i).sum::<u64>()|selected<<32)
}

fn hex(s:&[u8])->String { s.iter().map(|b|format!("{b:02x}")).collect() }
fn main() {
    let count:u64=std::env::args().nth(1).unwrap().parse().unwrap();
    let apps:Vec<String>=std::env::args().skip(2).collect();
    let mut seed=0xa55e_b1e5u64;
    for case in 0..count {
        let r=next(&mut seed);
        let mut context=(next(&mut seed) as u32)&0x7ffff;
        // Keep origin and Canvas products rarer than in a uniform draw.
        if r%4!=0 { context&=!0x48; }
        let mut more=(next(&mut seed) as u32)&0xff;
        let mut flags=next(&mut seed)<<31^next(&mut seed);
        let mut host=(next(&mut seed) as u32)&0x7fff;
        let mode=case%4;
        let pick=next(&mut seed);
        match mode {
            1 => { flags&=next(&mut seed)<<31^next(&mut seed); host&=next(&mut seed) as u32; context&=next(&mut seed) as u32; }
            2 => {
                // At most one worker exclusion is set, so each decides it.
                const FLAGS:[u64;15]=[15,21,17,24,14,45,26,27,43,7,8,20,34,13,55];
                const HOSTS:[u32;11]=[0,2,3,4,5,6,7,10,11,12,13];
                const CONTEXT:[u32;3]=[0,3,6];
                flags=0; host=0;
                context&=0x380;
                more&=(next(&mut seed) as u32)&0x3f;
                match (pick%31) as usize {
                    i if i<15 => flags=1<<FLAGS[i],
                    i if i<26 => host=1<<HOSTS[i-15],
                    i if i<29 => context|=1<<CONTEXT[i-26],
                    29 => more|=0x80,
                    _ => {}
                }
            }
            3 => { flags&=next(&mut seed)<<31^next(&mut seed); flags&=next(&mut seed); host&=next(&mut seed) as u32; context&=(next(&mut seed) as u32)&(next(&mut seed) as u32); }
            _ => {}
        }
        let app=&apps[(r>>8) as usize%apps.len()];
        LOG.with(|l| { let mut l=l.borrow_mut(); l.events.clear(); l.seed=next(&mut seed); l.mode=mode; });
        let result=segment(context,more,flags,host,app);
        let events=LOG.with(|l| l.borrow().events.iter().map(|(i,a,p,v)|format!("{i}:{a}:{}:{v}",hex(p))).collect::<Vec<_>>().join(","));
        let (status,word)=match result {
            Ok(w)=>(0,w),
            Err(e) if e.starts_with("origin qualification") =>(3,0),
            Err(_)=>(2,0),
        };
        println!("{case}\t{context}\t{more}\t{flags}\t{host}\t{}\t{events}\t{status}\t{word}",hex(app.as_bytes()));
    }
}
