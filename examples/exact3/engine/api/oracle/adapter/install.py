"""Build a scratch overlay. No test file or original checkout is edited."""
import sys
import shutil
from pathlib import Path

sys.path.insert(0,str(Path(__file__).resolve().parent.parent))
from harvest import prepare, splice, api, root, stock, scratch, reference

prepare()
# Keep generated unsafe FFI in its own package. The API retains forbid(unsafe_code).
bridge = root / 'engine/api/ea-k'
bridge.mkdir(exist_ok=True)
(bridge/'Cargo.toml').write_text("""[package]
name = "ea-k"
version = "0.1.0"
edition = "2021"
[lib]
path = "api.rs"
""")
(bridge/'build.rs').write_text("""fn main() {
    println!("cargo:rustc-link-search=native={}",env!("CARGO_MANIFEST_DIR"));
    println!("cargo:rustc-link-lib=static=engine_k");
    println!("cargo:rerun-if-changed=libengine_k.a");
}
""")
shutil.copy2(scratch/'abi/api.rs',bridge/'api.rs')
shutil.copy2(scratch/'libengine_k.a',bridge/'libengine_k.a')
manifest = (stock.parent/'Cargo.toml').read_text()
(api.parent/'Cargo.toml').write_text(manifest.replace('[dependencies]', '[dependencies]\nea-k = { path = "ea-k" }'))
lock = (reference/'Cargo.lock').read_text()
at = lock.index('dependencies = [\n',lock.index('name = "exact-engine-api"'))+len('dependencies = [\n')
(root/'Cargo.lock').write_text(lock[:at]+' "ea-k",\n'+lock[at:]+'\n[[package]]\nname = "ea-k"\nversion = "0.1.0"\n')

lib = (stock/'lib.rs').read_text()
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
    let record=Observation {session:h[0],revision:h[1],generation:h[2] as u32,node:h[3] as u32,
        node_generation:h[4] as u32,interaction:h[5] as u32,kind:h[6] as u32,phase:h[7] as u32,
        value_offset:h[8] as u32,value_count:h[9] as u32};
    (record,bytes[..h[9] as usize].to_vec())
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
(api/'lib.rs').write_text(lib)

view = (stock/'viewport.rs').read_text()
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
(api/'viewport.rs').write_text(view)

auth = (stock/'reply_authority.rs').read_text()
auth = auth.replace('use core::sync::atomic::{AtomicU64, Ordering};','').replace('BuildHasher, Hasher, RandomState','BuildHasher, RandomState')
auth=splice(auth,'pub fn construction(', """
    static SERIAL: std::sync::Mutex<u64>=std::sync::Mutex::new(0);
    static SALT: std::sync::LazyLock<u64>=std::sync::LazyLock::new(|| RandomState::new().hash_one(0u64));
    let mut process=SERIAL.lock().unwrap();
    let mut words=[*process,self.stamp.map_or(0,|s|s.0.get()),self.generation];
    assert!(ea_k::ea_mint(session,*SALT,&mut words).unwrap(),"reply construction identity space exhausted");
    *process=words[0];
    self.stamp=NonZeroU64::new(words[1]).map(ReplyStamp);
    self.generation=words[2];
    Construction{session,generation:self.generation,stamp:self.stamp.unwrap()}
""")
auth=splice(auth,'pub fn check_construction(', """
    let stamp=self.stamp.map_or(0,|s|s.0.get());
    for site in [Comparison::Session, Comparison::Generation, Comparison::Stamp] {
        let mask=if compares(site) {1 << site as u32} else {0};
        match ea_k::ea_check(session,self.generation,stamp,construction.session,construction.generation,
            construction.stamp.0.get(),mask).unwrap() {
            0=>(), 5=>return Err(Verdict::WrongSession),6=>return Err(Verdict::StaleGeneration),
            other=>panic!("unexpected construction code {other}")
        }
    }
    Ok(())
""")
auth=splice(auth,'pub fn admit(', """
    let c=Construction{session:info.session,generation:info.generation,stamp:*stamp};
    if let Err(v)=self.check_construction(session,&c,|_|true){return v}
    let ticket=issued(info.ticket);
    let (owner,value)=ticket.unwrap_or((0,Verdict::UnknownCapability));
    match ea_k::ea_owner_status(info.owner,owner,ticket.is_some(),value as u32).unwrap() {
        8=>Verdict::OwnerGone,11=>Verdict::UnknownCapability,code=>{assert_eq!(code,value as u32);value}
    }
""")
auth=auth.replace('if info.class() != Class::Durable {','if ea_k::ea_class_allowed(matches!(info.kind,Kind::Durable(_))).unwrap()!=0 {').replace('CapabilityInfo, Class, Kind','CapabilityInfo, Kind')
auth=splice(auth,'pub fn scene_generation(', """
    match ea_k::ea_scene_generation(self.0.get()).unwrap() {
        0=>Err("scene construction generations exhausted; restart the process".into()),
        n=>Ok(n)
    }
""")
auth=splice(auth,'pub fn rotate(', """
    let mut words=[self.stamp.map_or(0,|s|s.0.get()),self.generation];
    assert!(ea_k::ea_fence(&mut words).unwrap());
    self.stamp=NonZeroU64::new(words[0]).map(ReplyStamp);
    self.generation=words[1];
""")
(api/'reply_authority.rs').write_text(auth)

draw=(stock/'drawing.rs').read_text()
draw=draw.replace('DrawStamp(std::sync::Arc<()>)','DrawStamp(u64)')
draw=splice(draw,'pub fn advance(', """
    static SERIAL: std::sync::Mutex<u64>=std::sync::Mutex::new(0);
    let mut serial=SERIAL.lock().unwrap();
    let next=ea_k::ea_draw_stamp(self.0,*serial).unwrap();
    assert_ne!(next,0,"drawing identity space exhausted");
    *serial=next;
    DrawIncarnation{session:self.0,stamp:DrawStamp(next)}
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
(api/'drawing.rs').write_text(draw)
