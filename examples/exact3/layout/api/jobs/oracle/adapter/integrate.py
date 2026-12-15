from pathlib import Path
import hashlib, os, re, shutil, subprocess, sys

here=Path(__file__).resolve().parent
api=here.parents[2]
sys.path.insert(0,str(api/"oracle"))
from workspace import mirror, method, suite, RUST
out=Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"layout-jobs"

def prepare():
    work=mirror("jobs_adapter")
    src=work/"layout/api/src"
    path=src/"retirement.rs"
    old=path.read_text()
    docs=old[old.index("    /// The owner"):old.index("    pub fn job(")]
    path.write_text((here/"retire.rs").read_text().replace("    pub fn job(",docs+"    pub fn job("))
    path=src/"job.rs"
    text=path.read_text().replace("budget.remaining.saturating_sub(1)","jobs_k::ffi::la_jobs_offer(budget.remaining).unwrap()")
    text=text.replace("budget.remaining += withheld;","budget.remaining=jobs_k::ffi::la_jobs_credit(budget.remaining,withheld).unwrap();")
    from scheduler import install
    text=install(text)
    text=text.replace("writes: VecDeque<Write<T>>","writes: JobQueue<Write<T>>").replace("writes: VecDeque::new()","writes: JobQueue::new()")
    text=text.replace("use crate::no_std_collections::HashMap;","").replace("collections::{BTreeMap, LinkedList, VecDeque}","collections::LinkedList")
    text=text.replace("BTreeMap<ShapeTicket, (usize, ShapeInput)>","Vec<(ShapeTicket, (usize, ShapeInput))>")
    text=text.replace("stack: Vec<ActiveFrame>","stack: FrameStack")
    path.write_text(text+"\n"+(here/"writes.rs").read_text()+"\n"+(here/"stack.rs").read_text())
    import cold
    path=src/"job/cold.rs"
    path.write_text(cold.install(path.read_text()))
    import shape
    shape.install(src)
    for ref in (RUST/"layout/api/tests").rglob("*.rs"):
        assert ref.read_bytes()==(work/ref.relative_to(RUST)).read_bytes()
    lib=out/("libjobs_k-"+hashlib.sha256((out/"libjobs.a").read_bytes()).hexdigest()[:16]+".rlib")
    subprocess.run(["rustc","--edition=2024","--crate-type=rlib","--crate-name=jobs_k","-O",
                    out/"jobs.rs",f"-Lnative={out}","-lstatic=jobs","-o",lib],check=True)
    flags=f"-Ldependency={out} --extern=jobs_k={lib}"
    return work,dict(RUSTFLAGS=flags,RUSTDOCFLAGS=flags)

def integrated():
    work,env=prepare()
    return [suite(work,p,"--","--include-ignored",env=env) for p in ("exact-layout","exact-layout-columns")]

if __name__=="__main__": print(integrated())
