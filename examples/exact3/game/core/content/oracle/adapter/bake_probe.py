"""Compile the two actual LookBake and look_bake definitions in isolation.
Only the game's hook, description provider and host Fragment are fixtures.
The Wasm imports call the production K module in bake_probe.mjs.
"""
from pathlib import Path
import os, subprocess

here=Path(__file__).parent
stock=Path(os.environ['RUST_TREE'])/'game/core/src/look_read.rs'
target="wasm32-unknown-unknown"
lib=Path(subprocess.check_output(["rustc","--print","target-libdir","--target",target],text=True).strip())
if not list(lib.glob('libstd-*.rlib')):
    print("Rust release Wasm probe unavailable, no target std. K delivery tests still required.")
    Path("bake-probe.count").write_text("0")
    raise SystemExit(0)

fixture='''
use authoring::Authored;
pub trait Game {}
struct G;
impl Game for G {}
static mut COUNT: u32 = 0;
mod data { pub mod refusal { pub type Fragment = u32; } }
mod present { pub mod scopes { pub fn description(_:u64,_:u64)->u32 {752} } }
mod authoring {
    pub trait Authored { fn bake()->Option<super::LookBake>; }
    pub struct Description;
    impl Description {pub fn digest(&self)->u64 { 7 }}
    pub fn describe<G,A>()->Result<Description,String> {
        unsafe { super::COUNT+=1; }
        Ok(Description)
    }
}
struct Listing<const D:u64>;
impl<const D:u64> Authored for Listing<D> {
    fn bake()->Option<LookBake> {
        (D!=0).then_some(LookBake::new(D,&[]))
    }
}
mod k {
    #[link(wasm_import_module="env")]
    extern "C" { fn request(p:u32,d:u32)->u32; fn validate(f:u64,e:u64,p:u32,d:u32)->u32; }
    pub fn gc_content_describe_request(p:bool,d:bool)->Option<bool>{
        Some(unsafe {request(p as u32,d as u32)!=0})
    }
    pub fn gc_authoring_look_bake(f:u64,e:u64,p:bool,d:bool)->Option<u32>{
        Some(unsafe {validate(f,e,p as u32,d as u32)})
    }
}
fn run<const D:u64>()->u32 {
    unsafe { COUNT=0; }
    let code=match look_bake::<G, Listing<D>>() {
        Ok(Some(_))=>1, Ok(None)=>0, Err(e)=>e
    };
    code + unsafe { COUNT }*1000
}
#[no_mangle] pub fn mismatch()->u32 {run::<9>()}
#[no_mangle] pub fn matching()->u32 {run::<7>()}
#[no_mangle] pub fn absent()->u32 {run::<0>()}
#[no_mangle] pub fn layout()->usize {std::mem::size_of::<LookBake>()}
'''
for label,path,stop in [('stock',stock,'pub(crate) fn bytes('),
                         ('adapted',here/'look_read.rs','pub(crate) fn directory(')]:
    source=path.read_text()
    body=source[source.index('#[derive(Clone, Copy)]'):source.index(stop)]
    rust=Path(f"bake_{label}.rs")
    rust.write_text(fixture+body)
    subprocess.run(["rustc","--edition=2021","--target",target,"--crate-type=cdylib","-O",
                    "-Cdebug-assertions=off","-Adead_code","-Aunused_imports",rust],check=True)
subprocess.run(["node",here/"bake_probe.mjs"],check=True)
