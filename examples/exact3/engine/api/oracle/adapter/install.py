"""Build a scratch overlay. No test file or original checkout is edited."""
import hashlib
import sys
import re
import shutil
from pathlib import Path

sys.path.insert(0,str(Path(__file__).resolve().parent.parent))
from harvest import prepare, splice, api, root, stock, scratch, reference

prepare()
import challenge
from guard import install_guard
install_guard(scratch,api)
# Keep generated unsafe FFI in its own package. The API retains forbid(unsafe_code).
bridge = root / 'engine/api/ea-k'
bridge.mkdir(exist_ok=True)
# Cargo can reuse a build script (and its previous link-search output)
# across scratch overlays sharing a target dir. Give the bridge a distinct
# package identity for each location, native object and binding source.
lib = scratch/'libengine_k.a'
bindings = scratch/'abi/api.rs'
digest = hashlib.sha256(lib.read_bytes())
name = 'engine_k_' + digest.hexdigest()[:24]
# Mark only successful returns through the generated FFI wrapper. A skipped
# call returns the Rust type's default without emitting a return marker.
def instrument(match):
    signature,name,call=match.groups()
    assert 'laser_'+name+'(' in call
    # All six differential probes also test each binding independently.
    # Keep the status successful and replace only the returned value.
    ty=re.search(r'Result<(\w+),',signature)[1]
    poison={'bool':'!out_ret','u32':'u32::MAX-1','u64':'0','i64':'-2'}.get(ty,'Default::default()')
    if name=='ea_field_count': poison='0'
    if name=='ea_default_value': poison='41'
    after=challenge.changes.get(name)
    change=f'    if crate::alter("{name}") {{{after}}}\n' if after else ''
    return signature+"""
    static SKIP:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    if *SKIP.get_or_init(|| std::env::var("EA_SKIP_K").as_deref()==Ok("NAME")) {
        static FIRST:std::sync::Once=std::sync::Once::new();
        FIRST.call_once(||eprintln!("bypassed NAME"));
        return Ok(Default::default());
    }
""".replace("NAME",name)+call+"""
    static TRACE:std::sync::Once=std::sync::Once::new();
    TRACE.call_once(||if std::env::var_os("EA_TRACE").is_some(){eprintln!("returned from K NAME")});
    static POISON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    if *POISON.get_or_init(|| std::env::var("EA_POISON_K").as_deref()==Ok("NAME")) {
        static MARK:std::sync::Once=std::sync::Once::new();
        MARK.call_once(||eprintln!("replaced answer from K NAME"));
        return Ok(WRONG);
    }
""".replace("NAME",name).replace("WRONG",poison)+change
bridge_src=re.sub(r'(?ms)^(pub fn (ea_\w+)\([^\n]*\{\n)(.*?LaserError::from_status\(st\)\?;)',instrument,bindings.read_text())
bridge_src+="""
extern "C" { fn ea_entry_bits()->u32; }
pub fn entry_bits()->u32 {unsafe {ea_entry_bits()}}
"""
bridge_src+=Path('oracle/adapter/challenge.rs').read_text()
digest.update(bridge_src.encode())
digest.update(bytes(bridge.resolve()))
version = '0.1.0-k' + digest.hexdigest()[:24]
(bridge/'Cargo.toml').write_text(f"""[package]
name = "ea-k"
version = "{version}"
edition = "2021"
[lib]
path = "api.rs"
""")
shutil.copyfile(lib, bridge/f'lib{name}.a')
(bridge/'build.rs').write_text("""fn main() {
    let here = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    println!("cargo:rustc-link-search=native={}", here);
    println!("cargo:rustc-link-lib=static=K_LIBRARY");
    println!("cargo:rerun-if-changed=libK_LIBRARY.a");
}
""".replace("K_LIBRARY", name))
(bridge/'api.rs').write_text(bridge_src)
manifest = (stock.parent/'Cargo.toml').read_text().replace('[dev-dependencies]',
    '[dev-dependencies]\nexact-collection-door = { path = "collections" }')+"""
[[test]]
name = "ea_runtime"
path = "ea_runtime.rs"
harness = false
"""
(api.parent/'Cargo.toml').write_text(manifest.replace('[dependencies]', '[dependencies]\nea-k = { path = "ea-k" }'))
lock = (reference/'Cargo.lock').read_text()
at = lock.index('dependencies = [\n',lock.index('name = "exact-engine-api"'))+len('dependencies = [\n')
lock=lock[:at]+lock[at:].replace(' "exact-core-engine",',' "exact-collection-door",\n "exact-core-engine",',1)
(root/'Cargo.lock').write_text(lock[:at]+' "ea-k",\n'+lock[at:]+f'\n[[package]]\nname = "ea-k"\nversion = "{version}"\n')

lib = (stock/'lib.rs').read_text()
# Remove the private untagged derive and the conversions used by it.
start=lib.index('#[derive(Clone, Copy, Serialize, Deserialize)]\n#[serde(try_from = "ArrivalRecord"')
lib=lib[:start]+'#[derive(Clone, Copy)]\n'+lib[lib.index('pub struct Arrival',start):]
lib=lib[:lib.index('#[derive(Serialize, Deserialize)]\n#[serde(untagged)]')]+lib[lib.index('impl Arrival {'):]
lib=lib[:lib.index('impl TryFrom<ArrivalRecord>')]+lib[lib.index('impl From<Arrival> for f64'):]
lib+=Path('oracle/adapter/clock.rs').read_text()
lib = splice(lib,'fn try_from(ms: f64)',"""
    let bits=ea_k::ea_checked_reading(ms.to_bits()).unwrap();
    let ingress_bits=NonZeroU64::new(bits).ok_or("supply a finite reading on the session clock")?;
    Ok(Self{ ingress_bits, observed_ms:f64::NAN })
""")
lib = splice(lib,'pub fn ms(self)', 'f64::from_bits(ea_k::ea_arrival_ms(self.ingress_bits.get()).unwrap())')
lib = splice(lib,'fn eq(&self, other:',"""
    ea_k::ea_arrival_equal(self.ingress_bits.get(),other.ingress_bits.get(),
        self.observed_ms().map_or(0,|o|!o.to_bits()), other.observed_ms().map_or(0,|o|!o.to_bits())).unwrap()
""")
lib = splice(lib,'pub fn observation_text(', """
    if ea_k::ea_observation_text(value,record.value_offset,record.value_count).unwrap()!=0 {
        return Err(Verdict::Dropped)
    }
    // Rust requires a checked conversion for its borrowed str representation.
    let start=record.value_offset as usize;
    Ok(core::str::from_utf8(&value[start..start+record.value_count as usize]).unwrap())
""")
lib = splice(lib,'pub fn scroll_observation(', """
    let mut bytes=[0u8;701];
    let mut h=[0;10];
    assert_eq!(ea_k::ea_scroll(session,generation,target.revision,target.node,target.generation,
        offset.to_bits(),maximum.to_bits(),completed,&mut bytes,&mut h).unwrap(),0);
    let record=Observation {session:h[0],revision:h[1],generation:h[2].try_into().unwrap(),node:h[3].try_into().unwrap(),
        node_generation:h[4].try_into().unwrap(),interaction:h[5].try_into().unwrap(),kind:h[6].try_into().unwrap(),phase:h[7].try_into().unwrap(),
        value_offset:h[8].try_into().unwrap(),value_count:h[9].try_into().unwrap()};
    (record,bytes[..usize::try_from(h[9]).unwrap()].to_vec())
""")
lib=splice(lib,'pub fn with_observation(',"""
    let bits=ea_k::ea_observe(self.ingress_bits.get(),observed_ms.to_bits()).unwrap();
    if bits==0 {return Err("supply a finite reading on the session clock")}
    self.observed_ms=f64::from_bits(!bits);
    Ok(self)
""")
lib=splice(lib,'fn replay_delivery(',"""
    match ea_k::ea_default_method(8,arrival.is_some()).unwrap() {
        7=>self.deliver(capability,reply),
        u32::MAX=>Verdict::AppRefused,
        _=>unreachable!()
    }
""")
lib=splice(lib,'fn resize_recorded(',"""
    match ea_k::ea_default_method(12,recorded.is_some()).unwrap() {
        11=>(self.resize(viewport),None),
        u32::MAX=>(Verdict::AppRefused,None),
        _=>unreachable!()
    }
""")
lib=splice(lib,'fn completions_held(', 'ea_k::ea_default_value(6,0).unwrap()!=0')
lib=splice(lib,'fn retire_step(', 'ea_k::ea_default_value(21,0).unwrap()!=0')
lib=splice(lib,'fn next_turn_index(', 'ea_k::ea_default_value(19,self.turns(0).len().try_into().unwrap()).unwrap()')
lib=splice(lib,'fn post_worker(', 'match ea_k::ea_default_value(3,0).unwrap() {1=>Err(event),_=>unreachable!()}')
lib=splice(lib,'fn forget_turns(', 'let _=ea_k::ea_default_value(20,0).unwrap();')
lib=splice(lib,'pub fn observed_ms(', """
    let bits=ea_k::ea_current_observation(self.observed_ms.to_bits()).unwrap();
    (bits!=0).then(||f64::from_bits(!bits))
""")
lib=splice(lib,'pub fn into_parts(', '(self.event,ea_k::ea_capture_policy(0,false,self.secure_at_capture).unwrap())')
lib=splice(lib,'fn from(event: Event)', 'Self{event,secure_at_capture:ea_k::ea_capture_policy(0,true,false).unwrap()}')
lib=splice(lib,'pub fn observation(', """
    Self{event:Event::Observed{record,value},secure_at_capture:ea_k::ea_capture_policy(0,false,secure_at_capture).unwrap()}
""")
lib=splice(lib,'pub fn text(', """
    let mut w=[0;7];
    let secure_at_capture=ea_k::ea_capture_fields(2,0,node,0,text.len().try_into().unwrap(),secure_at_capture,&mut w).unwrap();
    assert_eq!((w[0],w[6]),(2,text.len() as u64));
    Self{event:Event::Text{node:w[2].try_into().unwrap(),text},secure_at_capture}
""")
lib=splice(lib,'pub fn key(', """
    let mut w=[0;7];
    let secure_at_capture=ea_k::ea_capture_fields(0,target.revision,target.node,target.generation,
        value.len().try_into().unwrap(),secure_at_capture,&mut w).unwrap();
    assert_eq!((w[0],w[6]),(0,value.len() as u64));
    let target=exact_scene::Target::new(w[1],w[2].try_into().unwrap(),w[3].try_into().unwrap());
    let kind=match w[4]{6=>exact_scene::NativeEvent::Key,_=>unreachable!()};
    Self{event:Event::Native{target,kind,request:w[5],value},secure_at_capture}
""")
lib=splice(lib,'pub fn map_firing<G>', """
    let tag=match &self {Self::Open(_)=>0,Self::Event(_)=>1,Self::Deliver(_)=>2,
        Self::Edit(_)=>3,Self::ClockFired(_)=>4};
    match (ea_k::ea_firing_request(tag).unwrap(),self) {
        (true,Self::ClockFired(row))=>Cause::ClockFired(map(row)),
        (false,Self::Open(row))=>Cause::Open(row),
        (false,Self::Event(row))=>Cause::Event(row),
        (false,Self::Deliver(row))=>Cause::Deliver(row),
        (false,Self::Edit(row))=>Cause::Edit(row),
        _=>unreachable!()
    }
""")
(api/'lib.rs').write_text(lib)

view = (stock/'viewport.rs').read_text()
# Native FFI runs only at runtime. Drop const on the seven methods in this
# integration overlay so every invocation goes to the generated library.
view=view.replace('pub const fn ', 'pub fn ')
view=splice(view,'pub fn new(', """
    let mut w=[0;55];
    w[39..43].copy_from_slice(&[x,y,width,height].map(f32::to_bits));
    ea_project(0,w).fold.segments[0]
""")
view=splice(view,'pub fn continuous(', 'ea_default_sample(true).fold')
view=splice(view,'pub fn none(', 'ea_default_sample(true).regions')
view=splice(view,'pub fn some(', """
    let mut w=[0;55];
    for (slot,n) in w[15..35].iter_mut().zip(edges.into_iter().flatten()){*slot=n.to_bits()}
    ea_project(1,w).regions
""")
view=splice(view,'pub fn from_viewport(', """
    let mut w=[0;55];
    w[7..10].copy_from_slice(&[viewport.width,viewport.height,viewport.font].map(f32::to_bits));
    ea_project(2,w)
""")
view=splice(view,'pub fn viewport(', """
    let s=ea_project(3,ea_words(*self));
    Viewport{width:s.width,height:s.height,font:s.font}
""")
view=splice(view,'pub fn layout_env(', """
    let s=ea_project(4,ea_words(*self));
    let SafeAreaInsets{top,right,bottom,left}=s.safe_area;
    LayoutEnv{safe_area:[top,right,bottom,left],viewport:[s.width,s.height],
        keyboard_height:s.keyboard_height,fold:s.fold,regions:s.regions}
""")
messages=re.findall(r'if code==(\d+): return ea_copy\(src: b("[^"]+"), edit dst:\)',Path('viewport.lsrk').read_text())
assert [int(i) for i,_ in messages]==list(range(1,12))
view+='\nconst EA_MESSAGES:[&str;11]=['+','.join(text for _,text in messages)+'];\n'
view+=Path('oracle/view_fields.rs').read_text()
view += (Path(__file__).parent/'viewport.rs').read_text()
for part,ty in enumerate(['ViewportSample','ViewportFold','LayoutRegions']):
    val=['*self','ViewportSample{fold:*self,..Default::default()}','ViewportSample{regions:*self,..Default::default()}'][part]
    view=splice(view,'pub fn validate(',f'ea_error(ea_k::ea_sample_status(&ea_words({val}),{part}).unwrap())',view.index('impl '+ty+' {'))
view=splice(view,'pub fn segment(', """
    let w=ea_words(ViewportSample{fold:*self,..Default::default()});
    let mut r=[0;4];
    ea_k::ea_lookup_segment(&w,x,y,&mut r).unwrap().then(|| {
        let [x,y,width,height]=r.map(f32::from_bits);
        SegmentRect{x,y,width,height}
    })
""")
view=splice(view,'pub fn edges_or(', """
    let [top,right,bottom,left]=safe_area;
    let w=ea_words(ViewportSample{regions:*self,safe_area:SafeAreaInsets{top,right,bottom,left},..Default::default()});
    let mut r=[0;4];
    assert!(ea_k::ea_lookup_edges(&w,region,&mut r).unwrap());
    r.map(f32::from_bits)
""")
view=splice(view,'pub fn is_valid(', 'ea_k::ea_valid_segment(self.x.to_bits(),self.y.to_bits(),self.width.to_bits(),self.height.to_bits()).unwrap()')
for ty,expr in [('ViewportFold','ea_default_sample(true).fold'),('LayoutEnv','ea_default_sample(true).layout_env()'),('ViewportSample','ea_default_sample(false)')]:
    view=splice(view,'fn default()',expr,view.index('impl Default for '+ty+' {'))
(api/'viewport.rs').write_text(challenge.viewport(view,(stock/'viewport.rs').read_text()))

import authority
(api/'reply_authority.rs').write_text(authority.adapt((stock/'reply_authority.rs').read_text()))

draw=(stock/'drawing.rs').read_text()
draw=draw.replace('DrawStamp(std::sync::Arc<()>)','DrawStamp(u64)')
draw=splice(draw,'pub fn new(session:', 'Self(ea_k::ea_draw_field(session,0,0).unwrap())')
draw=splice(draw,'pub fn session(', 'ea_k::ea_draw_field(self.session,self.stamp.0,0).unwrap()')
draw=splice(draw,'pub fn stamp(', """
    assert_eq!(ea_k::ea_draw_field(self.session,self.stamp.0,1).unwrap(),self.stamp.0);
    &self.stamp
""")
draw=splice(draw,'pub fn new(incarnation:', """
    let mut w=[0;4];
    assert!(ea_k::ea_ack_words(incarnation.session(),incarnation.stamp().0,shown.session,
        shown.revision,shown.generation,&mut w).unwrap());
    let shown=exact_scene::Acknowledgement::new(w[1],w[2],w[3].try_into().unwrap());
    Self{incarnation:DrawStamp(w[0]),shown}
""")
draw=splice(draw,'pub fn advance(', """
    static SERIAL:std::sync::Mutex<ea_k::EaSerial>=std::sync::Mutex::new(ea_k::EaSerial{value:0});
    let stamp=ea_k::ea_reserve(&mut *SERIAL.lock().unwrap()).unwrap();
    assert_ne!(stamp,0,"drawing identity space exhausted");
    DrawIncarnation{session:self.0,stamp:DrawStamp(stamp)}
""")
draw=splice(draw,'fn eq(', 'ea_k::ea_stamp_equal(self.0,other.0).unwrap()')
draw=splice(draw,'pub fn for_incarnation(', """
    let h=self.shown;
    match ea_k::ea_canvas_check(h.session,h.revision,h.generation,
        self.incarnation.0,incarnation.session(),
        incarnation.stamp().0).unwrap() {
        0=>Ok(h), 5=>Err(exact_model::Verdict::WrongSession),
        6=>Err(exact_model::Verdict::StaleGeneration), other=>panic!("unexpected canvas code {other}")
    }
""")
draw=draw.replace(', Serialize, Deserialize)]',')]')
draw+=Path('oracle/adapter/record.rs').read_text()+Path('oracle/adapter/drawing.rs').read_text()
(api/'drawing.rs').write_text(draw)

# Public re-export in the overlay lets the split image and collection
# packages use the same generated bindings without a second native library.
with (api/'lib.rs').open('a') as libfile:
    libfile.write('\n#[doc(hidden)] pub use ea_k;\n')
door=(stock/'collections.rs').read_text().replace('    collection_id, Edit,','    Edit,')
door=splice(door,'fn fmt(', 'ea_message(f,match self {Self::Replace(why)=>Some(why),Self::DifferentRows=>None})')
door=splice(door,'fn fmt(', 'ea_message(f,Some(self))',door.index('impl std::fmt::Display for ReplaceRefusal'))
door=splice(door,'pub fn kind(', '''
    ea_kind(match self {Self::Open{..}=>0,Self::Edit(_)=>1,Self::Read{..}=>2,
        Self::Replace{..}=>3,Self::CommitPage(_)=>4},false)
''')
door=splice(door,'pub fn kind(', '''
    ea_kind(match self {Self::Opened(_)=>0,Self::Edited(_)=>1,Self::Read(_)=>2,
        Self::Replaced(_)=>3,Self::Paged(_)=>4},true)
''',door.index('impl CollectionReply'))
(api/'collections.rs').write_text(challenge.collections(door+Path('oracle/adapter/collections.rs').read_text(),(stock/'collections.rs').read_text()))
example=api.parent/'collections/examples/ea_calls.rs'
example.parent.mkdir(exist_ok=True)
example.write_text('''
use exact_collection_door as door;
use exact_collection_api as store;
fn hex(data:&[u8])->String {data.iter().map(|b|format!("{b:02x}")).collect()}
fn main(){collection()}
'''+Path('oracle/collection.rs').read_text())

record=Path('oracle/adapter/record.rs').read_text()
images=(stock/'images.rs').read_text().replace('PartialEq, Serialize, Deserialize','PartialEq')
(api/'images.rs').write_text(images+'\nuse exact_engine_api::ea_k;\n'+record+'''
ea_record!(ImageSize,0,0=>session,1=>revision,2=>node,3=>generation,4=>source,5=>width,6=>height);
''')
example=api.parent/'examples/ea_wire.rs'
example.parent.mkdir(exist_ok=True)
example.write_text(Path('oracle/adapter/wire.rs').read_text()+Path('oracle/images.rs').read_text()+'\n#[cfg(exact_canvas_draw)]\n'+Path('oracle/draw.rs').read_text())

(api.parent/'examples/ea_probe.rs').write_text(Path('oracle/probe.rs').read_text().replace(
    'mod protocol;', 'mod protocol {\n'+Path('oracle/protocol.rs').read_text()+'\n}'))
extra=Path('oracle/adapter/extra.rs').read_text()
driver=Path('oracle/extra.rs').read_text().split('fn main(){',1)[1]
(api.parent/'examples/ea_extra.rs').write_text(extra+'''
#[cfg(not(exact_canvas_draw))]
fn main(){}
#[cfg(exact_canvas_draw)]
fn main(){
'''+driver)
