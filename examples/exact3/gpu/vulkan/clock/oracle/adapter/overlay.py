from pathlib import Path
import shutil, json, os, platform, re
import group as g

here=Path("oracle/adapter")
def replace(text,start,end,new):
    a=text.index(start)
    b=text.index(end,a)
    return text[:a]+new+"\n"+text[b:]

def host(ws):
    crate=ws/"vulkan"
    if platform.system()=="Darwin":
        for rel in ["Cargo.toml","src/lib.rs"]:
            p=crate/rel
            p.write_text(p.read_text().replace('target_os = "windows"','target_os = "windows", target_os = "macos"',1))
        p=crate/"src/present.rs"
        p.write_text(p.read_text().replace('#[cfg(target_os = "linux")]','#[cfg(any(target_os = "linux",target_os="macos"))]'))
        p=crate/"src/ffi/clock.rs"
        p.write_text(p.read_text().replace("CLOCK_MONOTONIC: c_int = 1","CLOCK_MONOTONIC: c_int = 6"))
    return crate

def adapt(crate):
    src=crate/"src"
    p=src/"pacing.rs"
    s=replace(p.read_text(),"impl State {","/// A Vulkan update",(here/"sink.rs").read_text())
    s=s.replace("    enabled: bool,","    enabled: bool,\n    ticket: u64,",1).replace("            enabled: false,","            enabled: false,\n            ticket: 0,",1)
    s=replace(s,"    fn advance_source(","impl<S: UpdateSource> FrameExecutor",(here/"source.rs").read_text())
    s=replace(s,"    fn wait(","    fn updates(",(here/"wait.rs").read_text())
    s=s.replace("self.sink.0.lock().unwrap().fault.take()","self.sink.0.lock().unwrap().fault()")
    p.write_text(s)
    p=src/"pacing/worker.rs"
    s=replace(p.read_text(),"    pub fn new(","impl<T: Control> Drop",(here/"worker.rs").read_text())
    s=replace(s,"    if result == ALOOPER_POLL_ERROR","pub(crate) trait Control",'''    let mut q=[result as u32 as u64,0,0,1];
    let good=clock_bridge::gv_clock_poll(&mut q).unwrap()==1;
    if q[1]!=0 {sink.exited("ALooper_pollOnce failed; fix: recover the Android pacing thread".into())}
    good
}
''')
    p.write_text(s.replace("stopping: bool,","q: [u64;4],"))
    p=src/"ffi/clock.rs"
    s=p.read_text().replace("unsafe { GetTickCount64() * 1_000_000 }",'''let mut q=[1,0,unsafe{GetTickCount64()},0,0];
    assert_eq!(clock_bridge::gv_clock_ns(&mut q).unwrap(),0);
    q[4]''')
    s=replace(s,'        assert_eq!(status','    }\n}', '''        let mut q=[0,status as u64,now.seconds as u64,now.nanoseconds as u64,0];
        assert_eq!(clock_bridge::gv_clock_ns(&mut q).unwrap(),0,"could not read CLOCK_MONOTONIC");
        q[4]''')
    p.write_text(s)
    p=src/"thread_join.rs"
    p.write_text(Path("../workers/oracle/adapter/thread_join.rs").read_text().replace("worker_bridge::","clock_bridge::"))

    for path in ["pacing.rs","pacing/worker.rs","thread_join.rs","ffi/clock.rs"]:
        target=src/path
        target.write_text(target.read_text().replace("clock_bridge::","crate::clock_bridge::"))
    shutil.copyfile(g.S/"abi/unit.rs",src/"clock_bridge.rs")
    p=src/"lib.rs"
    p.write_text(p.read_text()+"\n#[cfg(test)]\n#[allow(unsafe_code)]\nmod clock_bridge;\n")
    p=crate/"build.rs"
    p.write_text(p.read_text().replace("fn main() {}",'fn main() { println!("cargo:rustc-link-search=native='+str(g.S)+'"); println!("cargo:rustc-link-lib=static=extended"); }'))

def suite(ws,which):
    args=["cargo","test","--offline","--locked","--release","--config","profile.release.package.exact-gpu-vulkan.opt-level=0","--manifest-path",ws/"Cargo.toml","-p","exact-gpu-vulkan","--features","frame-pacing,surface-tests","--lib","--","--test-threads=1"]
    log=g.run(args,which+"-run",(0,101))
    cases=re.findall(r'^test (.*?) \.\.\. (ok|ignored|FAILED)',log,re.M)
    if not cases or "test result:" not in log:
        raise RuntimeError((g.S/(which+"-run.log")).read_text()[-2800:])
    return {k:sorted(n for n,v in cases if v==k) for k in ("ok","ignored","FAILED")}

def run():
    ws=g.S/"gpu"
    if ws.exists(): shutil.rmtree(ws)
    shutil.copytree(g.rust/"gpu",ws,ignore=shutil.ignore_patterns(".git","target"))
    crate=host(ws)
    saved=g.S/"stock-results.json"
    if os.environ.get("RETRY") and saved.exists():
        stock=json.loads(saved.read_text())
    else:
        stock=suite(ws,"stock")
        saved.write_text(json.dumps(stock))
    adapt(crate)
    result=suite(ws,"adapter")
    for p in (crate/"tests/support").glob("*.rs"):
        assert p.read_bytes()==(g.rust/"gpu/vulkan/tests/support"/p.name).read_bytes()
    assert result==stock and any("pacing::tests::regression" in name for name in result["ok"]), (stock["FAILED"],result["FAILED"])
    return dict(stock={k:len(v) for k,v in stock.items()},adapter=result,matched=True)
