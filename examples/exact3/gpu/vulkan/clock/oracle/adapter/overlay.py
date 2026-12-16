from pathlib import Path
import shutil, platform, re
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
    policies(crate/"src")
    src=crate/"src"
    p=src/"pacing.rs"
    s=replace(p.read_text(),"impl State {","/// A Vulkan update",(here/"sink.rs").read_text())
    s=s.replace("    enabled: bool,","    enabled: bool,\n    ticket: u64,",1).replace("            enabled: false,","            enabled: false,\n            ticket: 0,",1)
    s=replace(s,"    fn advance_source(","impl<S: UpdateSource> FrameExecutor",(here/"source.rs").read_text())
    s=replace(s,"    fn wait(","    fn updates(",(here/"wait.rs").read_text())
    s=s.replace("self.sink.0.lock().unwrap().fault.take()","self.sink.0.lock().unwrap().fault()")
    s=s.replace("fault: Option<String>,","rows: crate::clock_session::Rows,")
    s=s.replace("    ticket: u64,", "    ticket: u64,\n    gate: crate::clock_session::Rows,")
    s=s.replace("            ticket: 0,", "            ticket: 0,\n            gate: Default::default(),")
    s=s.replace("crate::clock_bridge::gv_clock_generation(&mut q).unwrap()", "self.gate.retain(&mut q)")
    s=s.replace("let fresh = State {", "let reason=retired.fault(); let mut fresh = State {").replace("fault: retired.fault.take(),","")
    s=s.replace("drop(retired);","""drop(retired);
        if let Some(text)=reason {
            let mut data=fresh.loan();
            data[21]=5;
            assert_eq!(fresh.rows.exchange(&mut data,text.as_bytes(),&mut []),0);
            fresh.apply(&data);
        }""")
    s=s.replace("match self.closing.take() {","""let mut q=[0,0,0,0,0,5,0,0];
        let action=self.gate.retain(&mut q);
        match (action,self.closing.take()) {""")
    s=s.replace("Some(Closing::Native(mut device)) =>", "(11,Some(Closing::Native(mut device))) =>")
    s=s.replace("Some(Closing::Released(old)) => old.replies,", "(12,Some(Closing::Released(old))) => old.replies,")
    s=s.replace("None => Vec::new(),","(0,None) => Vec::new(), _=>unreachable!(),")
    s=s.replace("if let Some(Closing::Native(device)) = self.closing.take() {","""let mut q=[0,0,0,0,0,5,0,0];
        if self.gate.retain(&mut q)==11 {
            let Some(Closing::Native(device))=self.closing.take() else { unreachable!() };""")
    p.write_text(s)
    p=src/"pacing/worker.rs"
    s=replace(p.read_text(),"    pub fn new(","impl<T: Control> Drop",(here/"worker.rs").read_text())
    s=replace(s,"    if result == ALOOPER_POLL_ERROR","pub(crate) trait Control",'''    let mut q=[result as u32 as u64,0,0,1];
    let good=clock_bridge::gv_clock_poll(&mut q).unwrap()==1;
    if q[1]!=0 {sink.exited(crate::clock_task::message(10,""))}
    good
}
''')
    p.write_text(s.replace("stopping: bool,","task: crate::clock_task::Task,"))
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
        target.write_text(re.sub(r"(?<!crate::)clock_bridge::","crate::clock_bridge::",target.read_text()))
    shutil.copyfile(g.S/"abi/unit.rs",src/"clock_bridge.rs")
    shutil.copyfile(g.S/"ownerabi/gvclock.rs",src/"clock_owner.rs")
    shutil.copyfile(g.S/"taskabi/gvtask.rs",src/"task_owner.rs")
    shutil.copyfile(here/"task.rs",src/"clock_task.rs")
    shutil.copyfile(here/"session.rs",src/"clock_session.rs")
    p=src/"lib.rs"
    p.write_text(p.read_text()+"\n#[cfg(test)]\n#[allow(unsafe_code)]\nmod clock_bridge;\n#[allow(unsafe_code)]\nmod clock_owner;\n#[allow(unsafe_code)]\nmod clock_session;\n#[allow(unsafe_code)]\nmod task_owner;\n#[allow(unsafe_code)]\nmod clock_task;\n")
    p=crate/"build.rs"
    p.write_text(p.read_text().replace("fn main() {}",'fn main() { println!("cargo:rustc-link-search=native='+str(g.S)+'"); println!("cargo:rustc-link-lib=static=extended"); println!("cargo:rustc-link-lib=static=gvclock"); println!("cargo:rustc-link-lib=static=gvtask"); }'))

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
    stock=suite(ws,"stock")
    adapt(crate)
    # The test support remains byte-identical. Use its original TimingScript
    # methods in a second module to submit the same two traces to K.
    code=(crate/"tests/support/timing_script.rs").read_text().split("#[test]")[0]
    (crate/"src/clock_inputs.rs").write_text(code+(here/"timing.in").read_text())
    with (crate/"src/lib.rs").open("a") as h: h.write("#[cfg(test)]\nmod clock_inputs;\n")
    result=suite(ws,"adapter")
    result["ok"].remove("clock_inputs::replay_clock_inputs")
    for p in (crate/"tests/support").glob("*.rs"):
        assert p.read_bytes()==(g.rust/"gpu/vulkan/tests/support"/p.name).read_bytes()
    assert sum("pacing::tests::regression" in name for name in result["ok"])==5
    return dict(stock={k:len(v) for k,v in stock.items()},adapter=result,stock_failures=stock["FAILED"],matched=result==stock and not stock["FAILED"],timing_traces=2)

def policies(src):
    p=src/"presentation_mode.rs"
    s=p.read_text().replace("    impl Warmth for AtomicUsize {",(here/"mode.in").read_text()+"    impl Warmth for AtomicUsize {")
    s=s.replace("self.fetch_add(1, Ordering::Relaxed);","change(self,2,Ordering::Relaxed);")
    s=s.replace("self.fetch_sub(1, Ordering::AcqRel);","change(self,3,Ordering::AcqRel);")
    s=s.replace("            self.visible\n","            crate::clock_bridge::gv_clock_mode(&mut [1,self.visible as u64,0,1,0,0]).unwrap()==1\n")
    s=s.replace("        true\n","        crate::clock_bridge::gv_clock_mode(&mut [0,0,0,1,0,0]).unwrap()==1\n")
    p.write_text(s)
    p=src/"pacing.rs"
    s=replace(p.read_text(),"    fn poll_by(","    fn expires(",(here/"poll.rs").read_text())
    s=s.replace("d.mode.visible = shown;",'''let mut q=[1,d.mode.visible as u64,0,4,shown as u64,0];
        assert_eq!(crate::clock_bridge::gv_clock_mode(&mut q).unwrap(),0);
        d.mode.visible=q[1]!=0;''')
    s=replace(s,"        if self.closing.is_some() && old.is_some()","        self.stop_source(until).map_err",(here/"recover.in").read_text())
    s=replace(s,"        if mismatch {","            old.close_generation",'''        q[5]=1;
        let mut action=crate::clock_bridge::gv_clock_generation(&mut q).unwrap();
        if action==6 {return Err(refused("generation mismatch"))}
        if action==8 {
            let Some(Closing::Native(old))=&mut self.closing else {unreachable!()};''')
    s=s.replace("        let mut device = match &self.closing {","""        if action==8 {
            q[5]=2;
            action=crate::clock_bridge::gv_clock_generation(&mut q).unwrap();
        }
        assert!(matches!(action,9|13));
        let mut device = match &self.closing {""")
    s=s.replace("self.generation = generation;",'''q[5]=3;
        assert_eq!(crate::clock_bridge::gv_clock_generation(&mut q).unwrap(),0);
        self.generation=q[0] as u32;''')
    s=s.replace("self.generation = self.generation.max(device.generation());",'''let mut q=[self.generation as u64,0,0,device.generation() as u64,0,4,0,0];
        assert_eq!(crate::clock_bridge::gv_clock_generation(&mut q).unwrap(),10);
        self.generation=q[0] as u32;''')
    p.write_text(s)
