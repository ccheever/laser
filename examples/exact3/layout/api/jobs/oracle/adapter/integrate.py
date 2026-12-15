from pathlib import Path
import hashlib, os, re, subprocess, sys, tempfile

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
    for package in ("api","columns"):
        for ref in (RUST/f"layout/{package}/tests").rglob("*"):
            if ref.is_file():
                assert ref.read_bytes()==(work/ref.relative_to(RUST)).read_bytes()
    # Mark a call only after the generated wrapper checked the K result.
    # One file per export avoids interleaved lines from parallel tests.
    source=(out/"jobs.rs").read_text()
    def record(match):
        return match[0]+"""
    static FIRST: std::sync::Once = std::sync::Once::new();
    FIRST.call_once(|| {
        if let Some(dir)=std::env::var_os("LA_JOBS_HITS") {
            std::fs::write(std::path::Path::new(&dir).join("EXPORT"),b"").unwrap();
        }
    });""".replace("EXPORT",match[1])
    source,n=re.subn(r"(?ms)^pub fn (la_jobs_\w+)\((?:(?!^\}).)*?LaserError::from_status\(st\)\?;",record,source)
    assert n==len(re.findall(r"^pub fn la_jobs_",source,re.M))>0
    traced=out/"jobs_traced.rs"
    traced.write_text(source)
    digest=hashlib.sha256((out/"libjobs.a").read_bytes()+traced.read_bytes()).hexdigest()
    lib=out/("libjobs_k-"+digest[:16]+".rlib")
    subprocess.run(["rustc","--edition=2024","--crate-type=rlib","--crate-name=jobs_k","-O",
                    traced,f"-Lnative={out}","-lstatic=jobs","-o",lib],check=True)
    flags=f"-Ldependency={out} --extern=jobs_k={lib}"
    return work,dict(RUSTFLAGS=flags,RUSTDOCFLAGS=flags)

def integrated():
    work,env=prepare()
    reports=[]
    for package in ("exact-layout","exact-layout-columns"):
        with tempfile.TemporaryDirectory(dir=out) as hits:
            report=suite(work,package,"--","--include-ignored",env={**env,"LA_JOBS_HITS":hits})
            report["runtime_calls"]=sorted(p.name for p in Path(hits).iterdir())
            assert {"la_jobs_open","la_jobs_enter","la_jobs_action","la_jobs_poll_release"}<=set(report["runtime_calls"])
            reports.append(report)
    return reports, probes(work,env)

def probes(work,env):
    results=[]
    for role,target,flags in [("control",mirror("jobs_control"),{}),("adapter",work,env)]:
        path=target/"layout/api/src/job/cold.rs"
        with path.open("a") as f:
            f.write("\n"+(here/"probes.rs").read_text())
        with tempfile.TemporaryDirectory(dir=out) as hits:
            result=suite(target,"exact-layout","--lib","jobs_audit::","--","--test-threads=1",
                         env={**flags,"LA_JOBS_HITS":hits},label="audit")
            assert result["passed"]==5
            result["role"]=role
            result["runtime_calls"]=sorted(p.name for p in Path(hits).iterdir())
            results.append(result)
    return results

if __name__=="__main__": print(integrated())
