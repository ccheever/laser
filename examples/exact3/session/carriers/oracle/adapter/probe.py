"""Seed early returns in temporary copies of the generated Rust bindings."""
from pathlib import Path
import os, re, subprocess
from .install import overlay

def probe(tree,d,run):
    stock=(tree/"session/src/carried.rs").read_text()
    s=overlay(stock)
    pre=Path("oracle/trace.rs").read_text().split('include!("body.rs")')[0]
    pre=pre[:pre.index("struct CapabilityInfo")]+"""
enum Kind {OneShot,Subscription,Durable(Recovery)}
enum Recovery {Idempotent,Unknown}
struct CapabilityInfo {ticket:u64,session:u64,generation:u64,owner:u64,kind:Kind}
fn cap(ticket:u64)->CapabilityInfo {
    CapabilityInfo{ticket,session:11,generation:22,owner:33,kind:Kind::Durable(Recovery::Unknown)}
}
"""
    body=s[s.index("/// Development observation"):s.index("    /// Open a hostless")]+"}\n"
    pre+='use std::path::Path;\ntype Carrying=Arc<dyn Fn(&Path)->Result<Starts,String>+Send+Sync>;\n'
    pre+='mod exact_engine_carrier {pub fn built(app:&std::path::Path)->Result<std::path::PathBuf,String>{Ok(app.to_owned())}}\n'
    body+=s[s.index("pub fn built()"):s.index("/// The app-source carriers")]
    pre+='type Hostless=Carried<(u64,Ticket)>;\ntype ModuleFactory=Box<dyn FnOnce(&Path,Vec<u8>,ModuleNotice)->Result<ModuleAsk,String>+Send>;\n'
    def module(src):
        return src[src.index("const COLLECTION_LINK:"):src.index("pub(crate) fn arm_session(")]
    body+=module(s)
    scenarios = ("factory", "module", "startup")
    scenario = "\n".join(Path("oracle", name+".rs").read_text() for name in scenarios)
    reference=stock[stock.index("/// Development observation"):stock.index("    /// Open a hostless")]+"}\n"
    reference+=stock[stock.index("pub fn built()"):stock.index("/// The app-source carriers")]
    reference+="fn registered(f:Carrying)->Carrying {f}\n"
    # Compare failed() in isolation. A second, deliberately bypassed path
    # uses the unmodified body under the same perturbation.
    failure=stock[stock.index("pub(crate) fn failed("):stock.index("\n}",stock.index("pub(crate) fn failed("))+2]
    rust_answer=failure.replace("fn failed(", "fn rust_answer(")
    inspect_failure="""
    if let Some(mode)=std::env::args().nth(1) {
        let f=if mode=="bypass" {rust_answer} else {failed};
        let Reply::Called(Err(error))=f("canary","probe") else {panic!()};
        println!("{}",error.message);
        return;
    }
"""
    (d/"baseline.rs").write_text(pre+reference+module(stock)+scenario+rust_answer+
        "fn main(){"+inspect_failure+"factory_trace();module_trace();startup_trace()}\n")
    run("rustc","--edition=2021","-Awarnings","baseline.rs",cwd=d)
    expected=run("./baseline",cwd=d)
    assert expected and expected=="".join(Path("oracle", name+".txt").read_text() for name in scenarios)
    names=[]
    def inject(match):
        name=match[1]
        names.append(name)
        def fault(mode):
            return f'''
        if std::env::var("{mode}").as_deref()==Ok("{name}") {{
            eprintln!("{{}} {name}", "{mode}");
            return Ok(Default::default());
        }}
'''
        after = fault("REPLACE")
        if name=="ses_carrier_message":
            # Change one byte of the successful K write, after the FFI call.
            # If the adapter formats in Rust or drops the loan, this cannot
            # reach the public failure text.
            after += """
        if tag==0 && source==b"canary" && why==b"probe" && dst==b"canary: probe"
           && std::env::args().nth(1).as_deref()==Some("perturb") {
            dst[0]=b'C';
        }
"""
        return match[0].replace("    let mut out_ret",fault("OMIT")+"    let mut out_ret").replace("    Ok(out_ret)",after+"    Ok(out_ret)")
    source=(d/"channel.rs").read_text()
    skipped=re.sub(r"(?ms)^pub fn (ses_carrier_\w+)\(.*?^}",inject,source)
    assert names and set(names)==set(re.findall(r"pub fn (ses_carrier_\w+)\(",source))
    (d/"faults.rs").write_text(skipped)
    (d/"smoke.rs").write_text(pre+'mod ses_bindings {include!("faults.rs");}\n'+body+scenario+rust_answer+'''
fn main(){'''+inspect_failure+'''
    factory_trace();
    module_trace();
    startup_trace();
    let app=Path::new("exe");
    let factory=built()(app).unwrap();
    assert_eq!(factory().get_program(),app.as_os_str());
    let refused=registered(Arc::new(|_| Err("missing".into())))(app);
    let mut denied=Carried::<CapabilityInfo>::new(refused,CarrierStarts::default());
    for key in 0..2 {
        let replies=denied.ask(key,cap(key),"source".into(),vec![]);
        let Reply::Called(Err(f))=&replies[0].1 else {panic!()};
        assert_eq!(f.message,"source: missing");
    }
    let mut h=[0;16];
    assert!(ses_carrier_new(&mut h,false).unwrap());
    assert_eq!(ses_carrier_ask(&mut h,1,true).unwrap(),1);
    assert!(ses_carrier_started(&mut h,1,false).unwrap());
    let mut c=CarrierChannel::new(Box::new(||Command::new("ok")));
    assert!(!c.is_pending());
    let seen=Arc::new(std::sync::atomic::AtomicBool::new(false));
    let flag=seen.clone();
    c.set_wake(Some(Arc::new(move || flag.store(true,std::sync::atomic::Ordering::Relaxed))));
    c.arm(true);
    assert!(seen.load(std::sync::atomic::Ordering::Relaxed));
    for key in 0..128 {
        assert!(c.carried.ask(key,cap(key),format!("s{key}"),vec![]).is_empty());
    }
    assert!(c.is_pending());
    c.carried.inbox.put(1,Heard::Answered(Answer{key:1,reply:Reply::Called(Ok(vec![4]))}));
    c.cancel(1);
    assert!(c.carried.inbox.lock().payloads.iter().all(Option::is_none));
    assert_eq!(c.carried.inbox.lock().h[3],127);
    let inbox=c.carried.inbox.clone();
    inbox.put(1,Heard::Answered(Answer{key:2,reply:Reply::Called(Ok(vec![7]))}));
    inbox.put(1,Heard::WriteFailed("bad".into()));
    inbox.put(1,Heard::Ended("exit".into()));
    let reply=c.receive(Duration::ZERO);
    assert_eq!(reply[0].0.fields(),[11,22,33,3,2]);
    let replies=c.receive(Duration::from_secs(5));
    assert_eq!(replies.len(),126);
    let Reply::Called(Err(f))=&replies[0].1 else {panic!()};
    assert_eq!(f.message,"s0: the carrier ended (bad; exit status: 17); the next call starts another");
    c.carried.ask(0,cap(0),"s0".into(),vec![]);
    assert_eq!(ses_carrier_retire(&mut c.carried.inbox.lock().h).unwrap(),1);
    c.retire();
    assert!(!c.is_pending());
    assert!(c.session_owned());
    {
        let w=c.carried.inbox.lock();
        assert_eq!(w.h.len(),16);
        assert_eq!(w.payloads.capacity(),0);
    }
    assert!(c.carried.ask(9,cap(9),"reopened".into(),vec![]).is_empty());
    assert!(c.is_pending());
    c.cancel(9);
    assert!(!c.is_pending());
    let mut state=[0;4];
    assert_eq!(ses_carrier_begin(&mut state,1,2,1).unwrap(),10);
    assert_eq!(ses_carrier_finish(&mut state,1,2,1,true,false).unwrap(),11);
    assert_eq!(ses_carrier_links(true,true).unwrap(),31);
    assert_eq!(ses_carrier_select(0,true).unwrap(),1);
    let mut row=ses_carrier_choice(4,1,7).unwrap();
    assert_eq!(ses_carrier_start(&mut row,false,0).unwrap(),2);
    assert_eq!((row.verifier,row.operation,row.consumed),(7,1,1));
    assert_eq!(ses_carrier_engine(true).unwrap(),1);
}
''')
    run("rustc","--edition=2021","-Awarnings","smoke.rs","-L.","-lstatic=carrier",cwd=d)
    assert run("./smoke",cwd=d)==expected
    control=run("./baseline","normal",cwd=d)
    assert run("./smoke","normal",cwd=d)==control
    perturbed=run("./smoke","perturb",cwd=d)
    bypass=run("./smoke","bypass",cwd=d)
    assert control.startswith("c") and perturbed=="C"+control[1:], "failed() discarded K's text"
    assert bypass==control and bypass!=perturbed, "Rust bypass was not detected"
    refused={"OMIT":[],"REPLACE":[]}
    for mode in refused:
        for name in names:
            result=subprocess.run(["./smoke"],cwd=d,capture_output=True,text=True,
                                  env={**os.environ,mode:name},timeout=30)
            assert (result.returncode or result.stdout!=expected) and mode+" "+name in result.stderr, (name,result)
            refused[mode].append(name)
    return refused["OMIT"],refused["REPLACE"],len(expected.splitlines()),dict(
        rust=control.strip(),perturbed=perturbed.strip(),rust_bypass=bypass.strip())
