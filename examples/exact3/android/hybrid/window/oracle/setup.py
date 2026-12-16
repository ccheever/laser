TARGETS=["--lib","--tests"]
WASM_TEST_FLAGS=["--wasm-ld-arg=-zstack-size=524288"]

def swap(s, name, change):
    start = s.index("{", s.index("fn "+name+"("))+1
    end = s.index("\n    }", start)
    return s[:start]+"\n"+change(s[start:end])+"\n"+s[end:]

def observe(s):
    s=swap(s,"from_bytes",lambda b: """
        let result=(||{""" + b + """})();
        if std::thread::current().name()!=Some("ah_window_images"){emit(20,&[result.is_ok() as u8],if result.is_ok(){&[1,2,3]}else{&[1,0]});}
        result""")
    s=s.replace("fn url_named(","fn original_url_named(")
    s=swap(s,"resize_window",lambda b:b.replace("let bottom =","let x=loan::resize(window,bars,keyboard,policy,safe);let bottom =")
        .replace("return None;","capture_resize(&x,0,viewport,edges,bottom,0.);return None;",1)
        .replace("self.resize(viewport","capture_resize(&x,1,viewport,edges,bottom,0.);self.resize(viewport")
        .replace("let verdict =","capture_resize(&x,2,viewport,edges,bottom,gap);let verdict =")
        .replace("if !matches!(verdict","action(5,[verdict as u64,0,0,0],matches!(verdict,Verdict::Accepted|Verdict::Idle) as u32);if !matches!(verdict"))
    s=s.replace("let _ = self.engine.resize_with_sample(sample);",FOLD+'emit(4,&narrow(&x),&narrow(&fold_words(sample.fold)));let _ = self.engine.resize_with_sample(sample);')
    s=s.replace("let url = if initial_url.is_empty() {","let x="+SLOTS+"; let mut flags=0;let url = if initial_url.is_empty() {flags|=1;")
    s=s.replace("if insets != SafeAreaInsets::default() {","if insets != SafeAreaInsets::default() {flags|=2;")
    s=s.replace("Some(bytes) => exact_engine_api::KeptAnswers::open_kept(&mut engine, url, bytes),","Some(bytes) => {flags|=4;exact_engine_api::KeptAnswers::open_kept(&mut engine, url, bytes)},")
    s=s.replace("open_res.map_err","if open_res.is_err() && saved_nav.is_none(){action(1,x,flags);}open_res.map_err")
    s=s.replace("let _ = engine.restore_nav_snapshot(bytes);","flags|=8;let _ = engine.restore_nav_snapshot(bytes);")
    s=s.replace("let mut session = Self::from_engine(engine);","action(1,x,flags);let mut session = Self::from_engine(engine);")
    s=swap(s,"open_url_at",lambda b:b.replace("Ok(_) => {","Ok(_) => {action(2,[1,0,0,0],3);").replace("Err(e) => {","Err(e) => {action(2,[0,0,0,0],4);"))
    s=swap(s,"restore_nav_snapshot",lambda b:b.replace("Ok(()) => true,","Ok(()) => {action(3,[1,0,0,0],1);true},").replace("Err(e) => {","Err(e) => {action(3,[0,0,0,0],4);"))
    return swap(s,"sync_auth_fence_at",lambda b:b.replace("if changed {","action(4,[changed as u64,0,0,0],if changed{3}else{0});if changed {"))

FOLD = "let x=[w.to_bits(),h.to_bits(),dual_screen as u32,horizontal as u32,hinge_x,hinge_w,hinge_y,hinge_h];"
SLOTS = "loan::slots(initial_url,insets,kept,saved_nav)"

def adapt(s):
    s=swap(s,"from_bytes",lambda b:"""
        assert_eq!(k::ah_window_from_bytes(0,true).unwrap(),1);
        let plan = exact_plan::Plan::decode(plan_bytes);
        match k::ah_window_from_bytes(1,plan.is_ok()).unwrap() {
            0 => Err(plan_diagnostic::message(plan.err().unwrap())),
            2 => {
                let app = exact_core_engine::ExactApp::new(plan.unwrap());
                assert_eq!(k::ah_window_from_bytes(2,true).unwrap(),3);
                Ok(Self{app})
            }
            _ => unreachable!(),
        }""")
    start=s.index("pub(crate) fn url_named(")
    s=s[:s.index("/// A refused URL")]+s[s.index("#[cfg(test)]",start):]
    s=swap(s,"resize_window",lambda b:"""
        let x=loan::resize(window,bars,keyboard,self.engine().keyboard_policy(),safe);
        let mut y=[0;9];
        let call=k::ah_window_resize_window(&x,&mut y).unwrap();
        if call==0 {return None;}
        let viewport=loan::view(&y);
        let edges=loan::insets(&y);
        match call {
            1=>{self.resize(viewport,edges,now_ms);}
            2=>{
                let mut sample=self.engine().viewport_sample();
                sample.width=viewport.width;
                sample.height=viewport.height;
                sample.font=viewport.font;
                sample.safe_area=edges;
                sample.keyboard_height=keyboard;
                let verdict=self.engine_mut().resize_placed(sample,f32::from_bits(y[8]));
                self.pump_loader(now_ms);
                if action(5,[verdict as u64,0,0,0])==0{return None;}
            }
            _=>unreachable!()
        }
        Some(f32::from_bits(y[7]))""")
    s=swap(s,"set_viewport_fold",lambda b:b[:b.index("sample.fold =")]+FOLD+"sample.fold=fold_words(&x);let _=self.engine.resize_with_sample(sample);")
    s=swap(s,"open_url_at",lambda b:"""
        let result=self.engine.open(url);
        let flags=action(2,[result.is_ok() as u64,0,0,0]);
        if flags&2!=0 {self.pump_loader(now_ms);}
        if flags&4!=0 {
            let e=result.err().unwrap();
            self.error=format!("open {} failed: {:?} ({})",url_named(url),e.reason,e.fix);
        }
        flags&1!=0""")
    s=swap(s,"restore_nav_snapshot",lambda b:"""
        let result=self.engine.restore_nav_snapshot(bytes);
        let flags=action(3,[result.is_ok() as u64,0,0,0]);
        if flags&4!=0 {self.error=result.err().unwrap();}
        flags&1!=0""")
    return swap(s,"sync_auth_fence_at",lambda b:"""
        let flags=action(4,[self.engine.sync_auth_fence() as u64,0,0,0]);
        if flags&2!=0 {self.pump_loader(now_ms);}
        flags&1!=0""")

def extra(pkg,oracle):
    from pathlib import Path
    import os,runpy
    if Path(os.environ["TMPDIR"]).name=="window" and "use crate::ah_k as k;" in (pkg/"src/window.rs").read_text():
        runpy.run_path(str(oracle/"controls.py"))["instrument"](pkg,oracle,{**ENTRIES,**OP_BYPASSES})
    import sys
    if Path(os.environ["TMPDIR"]).name=="window" and Path(sys.argv[0]).name=="group.py" and sys.argv[2:] in ([],["check"]):
        images(pkg,oracle)
    with (pkg/"tests/defect_spurious_history_entries.rs").open("a") as out:
        out.write("\n#[test] fn ah_history_hostless(){verify_hostless_history_entries();}\n")
    with (pkg/"src/window.rs").open("a") as out:
        out.write("\n"+(oracle/"boundary.rs").read_text())
        history=(pkg/"tests/defect_spurious_history_entries.rs").read_text()
        out.write("\n#[cfg(test)]\n"+history[history.index("const HISTORY_PROBE_APP"):history.index("fn repo_root")])
        out.write((oracle/"history.rs").read_text())

def images(pkg,oracle):
    files=pkg/"tests"
    source=(files/"defect_spurious_history_entries.rs").read_text()
    app=source.split('const HISTORY_PROBE_APP: &str = r##"',1)[1].split('"##;',1)[0]
    (files/"window-history.contract").write_text(app)
    (files/"window_images.rs").write_bytes((oracle/"images.rs").read_bytes())

def patch(pkg,oracle,capture):
    p=pkg/"src/window.rs"
    s=(observe if capture else adapt)(p.read_text())
    s=hooks(s,oracle,capture)
    loan=(oracle/"loan.rs").read_text()
    if not capture:
        loan=loan[:loan.index("pub fn slots(")]
    s+="\nmod loan {\n"+loan+"\n}\n"
    p.write_text(s+(oracle/("trace.rs" if capture else "adapter/window.rs")).read_text())

def prepare(pkg,oracle):
    import sys
    path=pkg/"src/window.rs"
    stock=path.read_text()
    if "bench" in sys.argv:
        # Time the original methods without any trace I/O.
        path.write_text(stock+'\npub(crate) use url_named as original_url_named;\n')
    else:
        patch(pkg,oracle,True)
        extra(pkg,oracle)
    if "bench" in sys.argv:
        trace=(oracle/"trace.rs").read_text()
        with path.open("a") as f:
            f.write("\nmod loan {"+(oracle/"loan.rs").read_text()+"}\n")
            f.write(trace[trace.index("pub(crate) fn fold_words"):trace.index("fn trace_error")])
    parts=[]
    for name in ("resize_window","set_viewport_fold"):
        start=stock.rindex("    pub",0,stock.index("fn "+name+"("))
        end=stock.index("\n    }",start)+6
        parts.append(stock[start:end])
    probe=(oracle/"float.rs").read_text().replace("// STOCK_METHODS","\n".join(parts))
    with path.open("a") as f:
        f.write("\n#[cfg(test)] pub(crate) mod float_probe {\nmod k {include!(concat!(env!(\"AH_ABI\"),\"/hybrid.rs\"));}\n"+probe+"\n}\n")
    timed=hooks(stock,oracle,False)
    start=timed.index("    fn new_in_app_with_hook<")
    body=timed[start:timed.index("\n    }",start)+6].replace("fn new_in_app_with_hook","fn ah_bench_window")
    with path.open("a") as stream:
        stream.write("\n#[cfg(test)] pub(crate) mod timing {\n")
        stream.write("use super::{AndroidApp, Session, AndroidMeasure, Engine, SafeAreaInsets, Viewport, ViewportFold, SegmentRect, original_url_named};\n")
        stream.write("mod loan {"+(oracle/"loan.rs").read_text()+"}\n")
        adapter=(oracle/"adapter/window.rs").read_text().replace("use crate::ah_k as k;",'mod k {include!(concat!(env!("AH_ABI"),"/hybrid.rs"));}')
        stream.write(adapter+"\nimpl Session {"+body+"\n}\n"+(oracle/"benchmark.rs").read_text()+"}\n")
    return TARGETS

def trace_counts(work):
    p=work/"trace.txt"
    rows=p.read_text().splitlines()
    from pathlib import Path
    import platform
    arch="arm64" if platform.machine() in ("arm64","aarch64") else "x86_64"
    pairs=[r.split(" ",1) for r in Path(__file__).with_name("zeros.tsv").read_text().splitlines()]
    local={v for a,v in pairs if a==arch}
    assert len(local)==2 and local<=set(rows)
    unique=sorted(set(rows)|{v for a,v in pairs})
    p.write_text("\n".join(unique)+"\n")
    import subprocess,os
    source=Path(__file__).with_name("zeros.rs")
    cmd=["rustc","--edition=2021","-O",source,"-L",work,"-l","static=fields","-o",work/"zeros"]
    subprocess.run(cmd,env=dict(os.environ,AH_ABI=str(work/"abi")),check=True)
    zeros=subprocess.check_output([work/"zeros"],text=True).splitlines()
    assert len(zeros)==4
    return dict(zero_command="rustc --edition=2021 -O window/oracle/zeros.rs -L $WORK -l static=fields",pairs=zeros,observed=len(rows),unique=len(set(rows)),other_arch=len(unique)-len(set(rows)))

def install(pkg,oracle):
    import runpy
    runpy.run_path(str(oracle/"adapter/providers.py"))["install"](pkg,oracle)
    patch(pkg,oracle,False)
    labels=oracle.parent/"vendor/plan/semantics/oracle/adapter/labels.rs"
    with (pkg/"src/window.rs").open("a") as out:
        out.write((oracle/"adapter/display.rs").read_text().replace("// PLAN_LABELS",labels.read_text()))
    import os
    from pathlib import Path
    if Path(os.environ["TMPDIR"]).name=="window":
        return {**ENTRIES,**SHARED}
    return ENTRIES

SHARED={
    **{entry:("0","exact_android","ah_window_boundary") for entry in
       ["ah_measure_start","ah_measure_continue","ah_measure_continue@1",
        "ah_measure_continue@2","ah_measure_continue@3"]},
    **{entry:("0","exact_android","ah_window_vm") for entry in
       ["ah_vm_query","ah_vm_complete","ah_waker_use"]},
    "ah_vm_release":("false","exact_android","ah_window_vm"),
}

ENTRIES={
        "ah_window_borrow":("0","exact_android","ah_window_boundary"),
        "ah_window_retire":("0","exact_android","a_refused_url_is_named"),
        "ah_window_new_in_app":("0","exact_android","a_refused_url_is_named"),
        "ah_window_resume":("0","exact_android","a_refused_url_is_named"),
        "ah_window_error":("0","exact_android","a_refused_url_is_named"),
        "ah_window_from_bytes":("0","exact_android","a_refused_url_is_named"),
        "ah_window_url_named":("256","exact_android","a_refused_url_is_named"),
        "ah_window_actions":("0","exact_android","a_refused_url_is_named"),
        "ah_window_resize_window":("0","exact_android","keyboard_policy_keeps_ime"),
        "ah_window_set_viewport_fold":("false","regressions_1241","viewport_fold_separating"),
    }

OP_BYPASSES={
    "ah_window_actions@2":("0","exact_android","a_refused_url_is_named"),
    "ah_window_actions@3":("0","exact_android","ah_window_boundary"),
    "ah_window_actions@4":("1","exact_android","ah_window_boundary"),
    "ah_window_actions@5":("0","exact_android","keyboard_policy_keeps_ime"),
}

CHANGES=[
    ("if op==1 or op==2: return ah_app_reply","if op==2: return ah_app_reply"),
    ("if b>=a or a!=a","if b>a or a!=a"),
    ("n==0 and c<=32","n==0 and c<32"),
    ("n>64: return ah_wn_label","n>=64: return ah_wn_label"),
    ("c!=43 and c!=45","c!=44 and c!=45"),
    ("dst[n]=c|32","dst[n]=c"),
    ("src.read_u32_le(i)==run","src.read_u32_le(i)!=run"),
    ("if not last: return n","if last: return n"),
    ("policy<2: bottom","policy<1: bottom"),
    ("w<=0.0 or h<=0.0","w<0.0 or h<=0.0"),
    ("bar-keyboard","bar+keyboard"),
    ("if safe: dst[8]=dst[7]","if safe: dst[8]=0"),
    ("lead+span<axis","lead+span<=axis"),
    ("axis*0.5","axis*0.25"),
    ("dst[13+a]=f32_to_bits(second)","dst[13+a]=f32_to_bits(first)"),
    ("x[3]!=0: flags=flags|8","x[3]!=0: flags=flags|4"),
    ("x[0]==0 or x[0]==2","x[0]==0 or x[0]==1"),
]

def hooks(s, oracle, capture):
    # Keep public signatures and the complete test module. Only the scratch
    # helper sees the constructor tag and the unfiltered input length.
    needle = "Self::new_in_app_with_hook(\n"
    for tag in (1, 2, 3):
        length = "0" if tag == 2 else "kept.map_or(0, |b| b.len() as u64)"
        args = f"{tag}, {length}," if capture else f"{tag},"
        s = s.replace(needle, needle.rstrip() + args + "\n", 1)
    name = "fn new_in_app_with_hook<M: AndroidMeasure>("
    s = s.replace(name, name + "hook_tag:u32," + ("incoming:u64," if capture else ""))
    pos = s.index("{",s.index(name))+1
    end = s.index("\n    }",pos)
    if not capture:
        s = s[:pos] + "\n" + (oracle/"adapter/boot.rs").read_text() + s[end:]
        s = s.replace("kept.filter(|_| is_primary && !rooted)", "kept")
        return s.replace('"failed to initialize Android Tier-2 JNI shaper bridge".into()', 'boot_message(5,0,"","")')
    body = s[pos:end]
    def mark(old, new):
        nonlocal body
        assert body.count(old)==1, old
        body = body.replace(old,new)
    mark("let mut engine =", "ops.push(4);let mut engine =")
    mark("before_open(&mut engine)?;", "if hook_tag!=1{ops.push(5);}before_open(&mut engine)?;ops.push(6);")
    mark("flags|=2;", "flags|=2;ops.push(7);")
    mark("flags|=4;", "flags|=4;ops.push(9);")
    mark("None => engine.open(url),","None => {ops.push(8);engine.open(url)},")
    mark("flags|=8;let _ = engine.restore_nav_snapshot(bytes);",
         "flags|=8;ops.push(10);if engine.restore_nav_snapshot(bytes).is_err(){*ops.last_mut().unwrap()|=128;}")
    mark("let mut session =", "ops.push(11);let mut session =")
    mark("session.pump_loader(0);","ops.push(12);session.pump_loader(0);")
    mark('format!("the session refused the plan: {r}")','trace_error(4,0,&r,"",format!("the session refused the plan: {r}"))')
    mark("open_res.map_err(|r| {", """let stage=*ops.last().unwrap();
        open_res.map_err(|r| {
            let msg=""")
    mark("r.fix\n            )","r.fix\n            );trace_error(stage,r.reason as u8+1,&original_url_named(url),r.fix,msg)")
    return s[:pos]+"""
        let slots = loan::slots(initial_url,insets,kept,saved_nav);
        let inputs = [hook_tag as u64,is_primary as u64,rooted as u64,
                      slots[0],slots[1],incoming,slots[3]];
        let mut ops:Vec<u8>=vec![];
        let result:Result<Session,String>=(||{"""+body+"""
        })();
        if result.is_err(){ *ops.last_mut().unwrap()|=128; }
        emit(21,&words(&inputs),&ops);
        result"""+s[end:]


def provider_evidence(work):
    import runpy
    from pathlib import Path
    provider=Path(__file__).parent/"adapter/providers.py"
    report=runpy.run_path(str(provider))["evidence"](work)
    import re
    binary,=re.findall(r"Running unittests src/lib.rs \((.+)\)",(work/"integrated.log").read_text())
    for log in ("capture.log","integrated.log"):
        assert "test ah_window_images ... ok" in (work/log).read_text()
    total,success,refused=map(int,(work/"images.txt").read_text().split())
    assert total==success+refused==1_000_000 and min(success,refused)>0
    report["images"]=dict(total=total,accepted=success,refused=refused,seed="69f4cca7")
    report["substitutions"]=runpy.run_path(str(Path(__file__).parent/"controls.py"))["check_stock"](work,binary)
    return report


CHANGES += [
    ("x[5]&x[7]", "x[5]|x[7]"),
    ("r.ticket==c.ticket", "r.ticket!=c.ticket"),
    ("if hook==0 or s[3]!=0", "if hook==0 or s[3]==0"),
    ("if (accepted&2)==0", "if (accepted&2)!=0"),
    ("if (r.flags&8)!=0", "if (r.flags&8)==0"),
    ("if c.status==5: return AH_WN_RELEASE", "if c.status==0: return AH_WN_RELEASE"),
    ("if op==AH_WN_RELEASE: return AH_WN_FAILED", "if op==AH_WN_RELEASE: return AH_WN_READY"),
    ('src:b"the window refused to open "', 'src:b"the window refused to reopen "'),
    ("if n>as_u64(dst.len): return n\n\treturn ah_wn_format", "if n>=as_u64(dst.len): return n\n\treturn ah_wn_format"),
]

CHANGES += [
    ("bars[i]&0x7fffffff","bars[i]&0xffffffff"),
    ("if carrier: first=7","if carrier: first=8"),
    ("dst[n]=r.slot","dst[n]=r.first"),
]
