"""Seed early returns in temporary copies of the generated Rust bindings."""
from pathlib import Path
import os, re, subprocess
from .install import overlay

def probe(tree,d,run):
    s=overlay((tree/"session/src/carried.rs").read_text())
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
    names=[]
    def inject(match):
        name=match[1]
        value={"u32":"0","u64":"0","bool":"false"}[match[2]]
        names.append(name)
        return match[0]+f'''
        if std::env::var("OMIT").as_deref()==Ok("{name}") {{
            eprintln!("skipped {name}");
            return Ok({value});
        }}
'''
    source=(d/"channel.rs").read_text()
    skipped=re.sub(r"pub fn (ses_carrier_\w+)\([^\n]*?\) -> Result<(bool|u32|u64), LaserError> \{",inject,source)
    assert names
    (d/"faults.rs").write_text(skipped)
    (d/"smoke.rs").write_text(pre+'mod ses_bindings {include!("faults.rs");}\n'+body+'''
fn main(){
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
    c.cancel(1);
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
    c.retire();
    assert!(!c.is_pending());
    assert!(c.session_owned());
    let mut state=[0;4];
    assert_eq!(ses_carrier_begin(&mut state,1,2,1).unwrap(),10);
    assert_eq!(ses_carrier_finish(&mut state,1,2,1,true,false).unwrap(),11);
    assert_eq!(ses_carrier_links(true,true).unwrap(),31);
    assert_eq!(ses_carrier_select(0,true).unwrap(),1);
    assert_eq!(ses_carrier_start(true,false,false).unwrap(),3);
    assert_eq!(ses_carrier_engine(true).unwrap(),1);
}
''')
    run("rustc","--edition=2021","-Awarnings","smoke.rs","-L.","-lstatic=carrier",cwd=d)
    run("./smoke",cwd=d)
    for name in names:
        result=subprocess.run(["./smoke"],cwd=d,capture_output=True,text=True,env=dict(os.environ,OMIT=name))
        assert result.returncode and "skipped "+name in result.stderr, (name,result)
    return names
