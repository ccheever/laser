"""Compile the overlay bodies beside their original Rust counterparts."""
import json
import os
import re
from pathlib import Path

here=Path(__file__).parent
control=here.parent/"controls"


def transient(src):
    setup=(here.parent/"memory.in").read_text().split("#[test]\nfn allocation_traces")[0]
    setup=setup.replace('#[path="../src/native_result.rs"] mod native_result;', """
    mod native_result {
        #[derive(Debug)]
        pub enum Error {Vulkan(ash::vk::Result),Refused(String)}
        impl From<ash::vk::Result> for Error {
            fn from(e:ash::vk::Result)->Self{Self::Vulkan(e)}
        }
        pub enum Point {CreateImage=1,Allocate=2,BindImage=3}
    }""")
    setup=setup.replace('fn inject(&self,_:Point)->Result<()> { Ok(()) }',"""
    fn inject(&self,p:Point)->Result<()> {
        self.raw.event([1547,0,p as u64,0]).unwrap();
        if self.raw.input[1]==p as u64 {Err(vk::Result::ERROR_DEVICE_LOST)}else{Ok(())}
    }""").replace("pub enum Point {","#[derive(Copy,Clone)] pub enum Point {")
    # Give both implementations the same generated heap and allocation.
    setup=setup.replace("memory_requirements.size=SIZE","memory_requirements.size=SIZE^self.input[4]")
    setup=setup.replace("[1,17].into_iter()", "[(self.input[4] as u32 & 31)|1,17].into_iter()")
    setup=setup.replace("fn count(&self,_:bool) {}", """
    fn count(&self,created:bool) {
        self.raw.event([1600,created as u64,0,0]).unwrap();
    }""")
    setup=setup.replace("Self{raw,cx:cx.clone()}", "cx.count(true);Self{raw,cx:cx.clone()}")
    setup=setup.replace("self.raw.as_raw(),0,0]).unwrap();","self.raw.as_raw(),0,0]).unwrap();self.cx.count(false);")
    setup=setup.replace("struct Context { raw:", "struct Context { idle_wait:RefCell<Option<()>>, native_loss:std::cell::Cell<bool>, raw:")
    body=(src/"ffi/transient.rs").read_text()
    body=body[body.index("use super::*;"):body.index("#[cfg(test)]\nmod tests")]
    return ("pub mod transient_case { use super::gv_objects_bridge;\n"+
            setup.replace("// transient implementation",body)+
            (control/"transient.in").read_text()+"}\n")


def render(src):
    setup=(here.parent/"render_pass.in").read_text().split("#[test]")[0]
    setup=setup.replace("struct Raw(u64, Rc<RefCell<Vec<u64>>>);",
                        "struct Raw(u64, Rc<RefCell<Vec<u64>>>,u32);")
    setup=setup.replace("fn inject(&self, _:Point) -> Result<()> { Ok(()) }","""
    fn inject(&self,_:Point)->Result<()> {
        self.raw.1.borrow_mut().push(15);
        if self.raw.2==1 {Err(vk::Result::ERROR_DEVICE_LOST)}else{Ok(())}
    }""")
    setup=setup.replace("Ok(vk::RenderPass::null())","""
        if self.2==2 {Err(vk::Result::ERROR_OUT_OF_DEVICE_MEMORY)}else{
            Ok(<vk::RenderPass as vk::Handle>::from_raw(4294967315))
        }""")
    setup=setup.replace("// include ffi/render_pass",(src/"ffi/render_pass.rs").read_text())
    return ("pub mod render_case {use super::gv_objects_bridge;\n"+setup+
            (control/"render.in").read_text()+"}\n")


def live(src):
    context=(here.parent/"cache.in").read_text().split("    // include legacy")[0]
    context=context.replace('#[path="../src/convert.rs"] mod convert;', 'mod convert {\n'+(src/"convert.rs").read_text()+'\n}')
    legacy=(src/"legacy.rs").read_text().replace("//!", "//").replace("use crate::{","use super::{")
    legacy=legacy.replace('crate::trace::','super::trace::')
    legacy=legacy.replace('#[cfg(all(test, feature = "corpus"))]',"")
    using="use super::super::gv_objects_bridge; use std::cell::{RefCell,Cell}; use super::trace::Seed;"
    if "use ash::vk::Handle;" not in legacy:
        using+="use ash::vk::Handle;"
    return "pub mod live {"+context+using+legacy+(control/"live.in").read_text()+"} pub use legacy::histories;}"

def extract(src):
    res=(src/"resources.rs").read_text()
    legacy=(src/"legacy.rs").read_text()
    tr=(src/"ffi/transient.rs").read_text()
    def before(s,a,b):
        at=s.index(a)
        return s[at:s.index(b,at)]
    if "gv_objects_minimums" in res:
        sizes=res[res.index("fn minimums("):]
    else:
        limits=(src/"preflight/limits.rs").read_text()
        sizes="type Minimums=BTreeMap<(u32,u32),u64>;\n"+before(limits,"pub(crate) fn minimums(","\n}")+"\n}\n"
    if "gv_objects_storage" in res:
        table=before(res,"#[derive(Default)]\npub(super) struct Objects", "macro_rules! resources")
    else:
        table=("use std::{collections::HashMap,hash::{BuildHasherDefault,Hasher}};"+
               before(res,"#[derive(Default)]\npub(super) struct FxHasher","pub(super) type FxSet")+
               before(res,"pub(super) type Objects =", "macro_rules! resources"))
    storage="pub mod storage {use super::gv_objects_bridge;use exact_gpu_device::Kind;type Object=u64;"+table+(control/"storage.in").read_text()+"}"
    mem=(src/"ffi/resources.rs").read_text()
    layout=before(mem,"    pub fn set_layout(","    pub fn descriptor_set(")
    return "".join([
        transient(src), render(src), live(src), storage,
        "pub mod layout { use super::gv_objects_bridge;\n",
        (control/"layout.in").read_text().replace("// layout body",layout),"}\n",
        "use super::*;\nstruct View {desc:Desc,base_mip:u32}\n",
        before(res,"#[derive(Default)]\npub(super) struct FxHasher","pub(super) type FxMap"),
        "impl View {\n",before(res,"    pub fn mip_size","pub(super) struct Sampler"),
        before(res,"#[derive(Clone, Copy, Default)]\nstruct Feedback","fn reads_constant"),
        before(tr,"pub(crate) fn select_lazily","\n}")+"\n}\n",
        before(legacy,"pub(super) const BOUND","/// A cached object"),
        before(legacy,"fn evict<","\n}")+"\n}\n",
        sizes,(control/"minimums.in").read_text(),(control/"helpers.in").read_text(),
    ])


def audit(work,rust,overlay,run,entries,quick=False):
    definitions = "mod stock {\n"+extract(rust)+"}\nmod port {\n"+extract(overlay)+"}\n"
    program=(control/"audit.in").read_text()
    checks=re.findall(r'check!\("([^"]+)"',program)
    assert {x.split(".")[0] for x in checks}=={x[2] for x in entries}
    changes={
        "storage": '''match (WHICH.get(),q[0]) {
            ("storage.get",0) if q[5]==0=>q[6]=0,
            ("storage.staged",0) if q[5]!=0=>q[6]=0,
            ("storage.insert",1) if q[6]==1=>q[7]=1,
            ("storage.publish",2)=>{let pos=q.len()-q[5] as usize-1; q[pos]=1;},
            ("storage.remove",3) if q[6]==1=>q[7]=1,
            _=>{}
        }''',
        "live": """match (WHICH.get(),q[0]) {
            ("live.lookup",0) if q[5]!=0=>q[5]^=1,
            ("live.insert",1)=>{
                let mut p=7;
                while p<7+q[4] as usize {
                    if q[p+1]==q[2] {q[p+1]^=1;}
                    p+=6+q[p+5] as usize;
                }
            },
            ("live.commit",2) if q[4]>0=>{
                let mut p=7;
                while p<7+q[4] as usize {
                    q[p+2]=99;
                    p+=6+q[p+5] as usize;
                }
            },
            ("live.evict",3)|("live.retire",4)=>q[5]=0,
            ("live.counts",5)=>q[6]^=1,
            _=>{}
        }""",
        "minimums":"if q[0]>0 {q[3]^=1;}",
        "hash":"q[0]^=1;",
        "trim":"q[0]=0;",
        "feedback":"q[1]^=1;",
        "mip":"q[3]^=1;",
        "create":'if WHICH.get()!="render.path" && result==0 {q[9]^=1;}',
        "render_pass":'if WHICH.get()=="render.path" {q[0]=1;}',
        "transient":'if WHICH.get()=="transient.memory" && result==0 && q[3]==1 {q[9]^=1;} if WHICH.get()=="transient.refusal" && result==2 && q[63]==3 {q[69]^=1;}',
        "lazy":"return Ok(32);",
    }
    bridges=set(re.findall(r"gv_objects_bridge::gv_objects_(\w+)\(",definitions))
    assert bridges==set(changes),bridges
    wrappers=[]
    for name,change in sorted(changes.items()):
        wrappers.append(f"""
    pub fn gv_objects_{name}(q:&mut [u64])->Result<u32,compiled::LaserError>{{
        let result=compiled::gv_objects_{name}(q)?;
        TRACE.set(TRACE.get()+1);
        if DAMAGE.get(){{{change}}}
        Ok(result)
    }}
""")
    source=program.replace("// definitions",definitions).replace("// wrappers","".join(wrappers))
    path=work/"controls.rs"
    path.write_text(source)
    artifacts=[]
    for line in (Path(os.environ["S"])/"cargo.log").read_text().splitlines():
        if line.startswith("{"):
            row=json.loads(line)
            if row["reason"]=="compiler-artifact": artifacts.append(row)
    libs={item["target"]["name"]:Path(p) for item in artifacts for p in item["filenames"] if p.endswith(".rlib")}
    args=["rustc","--edition=2024","-O",path,"-L",work,"-lstatic=overlay","-o",work/"controls"]
    for folder in sorted({p.parent for p in libs.values()}):
        args.append("-Ldependency="+str(folder))
    for name in ("ash","exact_gpu_device"):
        args.extend(["--extern",name+"="+str(libs[name])])
    run(args,"controls-build")
    count=4096 if quick else 1_000_000
    log=run([work/"controls","active","all"],"active",{"GV_GENERATED":str(count)})
    assert re.findall(r"controlled (\S+)",log)==checks
    totals=list(map(int,re.search(r"hash comparisons (\d+) (\d+) (\d+)",log).groups()))
    assert totals==[count]*3
    generated=dict(zip(["bytes","u32","u64"],totals))
    native=re.findall(r"native (\w+) (\d+)",log)
    assert {name for name,_ in native}=={"render","transient","lazy","feedback","mip","evict","layout","minimums","live","storage"}
    for name,n in native:
        assert int(n)==count
        generated[name]=int(n)
    refused={}
    for mode,error in [("skip","skipped"),("discard","discarded")]:
        refused[mode]=[]
        for entry in checks:
            output=run([work/"controls",mode,entry],mode+"-"+entry,allowed=(101,))
            assert error+" K in "+entry in output,output
            refused[mode].append(entry)
    return dict(entries=checks,refused=refused,generated=generated)
