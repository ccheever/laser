"""Run public edge inputs, counting completed native calls in a probe-only binding."""
import difflib, hashlib, json, re, shutil
from pathlib import Path

METHODS = "init step need intrinsic contribute area edges another edge finish".split()

def measured_library(run,abi,work):
    # Mark only successful returns from the generated FFI calls. A call to a
    # different session method cannot satisfy the method under observation.
    src=(abi/"sizing.rs").read_text()
    marks=[]
    for i,name in enumerate(METHODS):
        pattern=rf"(?ms)(^    pub fn r#{name}\(.*?^        status\([^\n]*\)\?;)"
        src,n=re.subn(pattern,rf"\1\n        super::SEEN.fetch_or({1<<i},std::sync::atomic::Ordering::Relaxed);",src)
        assert n==1,name
        marks.append(f'"{name}" => {1<<i},')
    src+="""
use std::sync::atomic::{AtomicU32,Ordering::Relaxed};
static SEEN: AtomicU32=AtomicU32::new(0);
static MISSED: AtomicU32=AtomicU32::new(0);
pub fn reset(){ SEEN.store(0,Relaxed); }
pub fn require(name:&str){
    let bit=match name {
"""+"\n".join(marks)+"""
        _ => unreachable!(),
    };
    if SEEN.load(Relaxed)&bit==0 { MISSED.fetch_or(bit,Relaxed); }
}
pub fn skipped()->u32 { MISSED.load(Relaxed) }
"""
    binding=work/"observed.rs"
    binding.write_text(src)
    lib=work/"libobserved.rlib"
    run("rustc","--edition=2021","--crate-type=rlib","--crate-name","gd_sizing",binding,
        "-Lnative="+str(abi),"-lstatic=gd","-o",lib)
    return lib

def samples(run,rust,work,abi):
    logs=run("cargo","build","--offline","--locked","-p","exact-layout-grid","--message-format=json",cwd=rust)
    libs=[Path(f) for line in logs.splitlines() for f in json.loads(line).get("filenames",[]) if f.endswith(".rlib")]
    layout,=[p for p in libs if p.name.startswith("libexact_layout-")]
    lib=measured_library(run,abi,work)
    src=work/"edge_src"
    shutil.copytree(rust/"layout/grid/src",src)
    shutil.copyfile("oracle/edges.rs",src/"edges.rs")
    driver=src/"driver.rs"
    driver.write_text((src/"lib.rs").read_text()+"\nmod edges; fn main(){edges::run();}\n")
    sizing=src/"sizing.rs"
    stock=sizing.read_text()
    adapter=Path("oracle/adapter/sizing.rs").read_text()

    def execute(code,mode,label):
        sizing.write_text(code)
        dest=work/(label+"_"+mode)
        flags=["-O","-Cdebug-assertions=no","-Coverflow-checks=no"] if mode=="release" else ["-Cdebug-assertions=yes","-Coverflow-checks=yes"]
        run("rustc","--edition=2021",driver,*flags,
            *["-Ldependency="+str(d) for d in sorted({p.parent for p in libs})],
            "--extern=exact_layout="+str(layout),"--extern=gd_sizing="+str(lib),"-o",dest,cwd=rust)
        data,mask=run(dest).rsplit("skipped\t",1)
        return data,[m for i,m in enumerate(METHODS) if int(mask)&(1<<i)]

    # A full Rust fallback and the narrower A3 fallback produce the right
    # numbers. Both must fail the same call check as the real candidate.
    for mode in ("debug","release"):
        ref,skips=execute(stock,mode,"rust")
        assert skips==METHODS,skips
        data,missing=execute(adapter,mode,"adapter")
        yield mode,ref,data,missing
    signature="pub(crate) fn finalize_simple_tracks("
    helpers=stock[stock.index("#[derive(Clone, Copy, Default)]"):stock.index("#[inline]\nfn merge_single")]
    skip=adapter[:adapter.index(signature)]+helpers+stock[stock.index(signature):]
    data,missing=execute(skip,"release","bypass")
    assert data==ref and missing==["finish"],missing

def check_edges(run,rust,work,abi):
    modes={}
    for mode,ref,data,missing in samples(run,rust,work,abi):
        assert not missing, f"{mode}: no completed K call for {missing}"
        vectors=Path("oracle")/("edges-"+mode+".tsv")
        assert vectors.read_text()==ref, f"Rust answers changed in {vectors}"
        if ref!=data:
            raise AssertionError("".join(difflib.unified_diff(ref.splitlines(True),data.splitlines(True)))[:2500])
        modes[mode]=dict(rows=len(data.splitlines()),sha256=hashlib.sha256(data.encode()).hexdigest())
    return dict(modes=modes,checked_methods=METHODS,rust_fallbacks_refused=METHODS,finalizer_only_refused=True)
