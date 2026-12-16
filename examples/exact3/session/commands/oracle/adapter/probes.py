"""One non-default observation for every projected K function.

For the substitution control, disturb the checked ABI result after a
successful call. A projection that supplies the undisturbed Rust answer
will now fail. The unmodified path must observe the disturbance.
"""
import re, subprocess
from pathlib import Path
from adapter.install import project

def control(work,tree,run):
    args=lambda tag,val=0:f"SesCliArg{{tag:{tag},value:{val}}}"
    req=lambda op,serial=1:f"SesRequest{{session:7,epoch:2,serial:{serial},op:{op},resource:1,..Default::default()}}"
    cases={
        "clock":('b"+5"',args(1,5)),
        "scroll":('false,true,b"1"',args(2,"1f64.to_bits()")),
        "wait":('b"1",true,false,false,false,true,false',args(1,1)),
        "answer":('true,false,false,0',args(0,200)),
        "ticket":('b"27"',args(0,27)),
        "set_token":('true,false,false,b""',"16"),
        "set_style":("false,true","1"),
        "open":("true,true","2"),
        "turns_recorded":("false,true","2"),
        "verify":("false","5000"),
        "ready":('b"ready"',args(0,5)),
        "clock_time":("4.,1,0,1.","5."),
        "settle":("21,true,1,true,1","true"),
        "released":("false,2,&[1,2]","true"),
        "inspect":('b"x",0,1',"true"),
        "show":('b"ios",true,true',"2"),
        "wait_result":("true,true","true"),
        "input":("1,2","true"),
        "close":("false,1","3"),
        "refused":("6","5"),
        "authored_test":("2,1,1","2"),
        "begin":("7,2,false",req(1)),
        "undo":("7,2",req(8)),
        "open_host":("7,2",req(11)),
        "next":("&"+req(1)+",&SesCompletion{session:7,epoch:2,serial:1,resource:1,..Default::default()}",req(3,2)),
    }
    text={
        "error":('10,b""',"give `+<ms>` or `settle`"),
        "not_saved":('0,false,false,1,1,0,0,0,b""',"1 edit the app took was refused by the collection's writer"),
        "settled":('b"/",b"1",2,&[3]',"/ at 1: 2 released, cancelled [3]\n"),
        "reopen":('b"/",b"1",false,false',"/ at 1\n"),
        "handles":('b"a",b"b",b"c",b"d",b"e",true,1',"a: b c d e (1 ms)\n"),
        "leases":('b"held",1,false,0,true',"held; taken 1; expiry until released; alive true\n"),
        "requests":('2,false,b"GET",b"/",b""',"2 GET /\n"),
        "reply":('21,false,b""',"Reply refused\n"),
    }
    for name,(a,answer) in text.items():
        cases[name]=(a+",&mut dst",str(len(answer.encode())))
    cli=project((tree/"session/src/cli.rs").read_text())+Path("oracle/adapter/time.rs").read_text()
    calls=set(re.findall(r"k::ses_cli_(\w+)\(",cli))
    code=(work/"commands.rs").read_text()
    assert set(cases)==calls==set(re.findall(r"^pub fn ses_cli_(\w+)\(",code,re.M)),calls^set(cases)
    checks=[]
    for i,(name,(arguments,expected)) in enumerate(cases.items(),1):
        func="ses_cli_"+name
        pos=code.index("{",code.index("pub fn "+func+"("))+1
        end=code.index("\n}",pos)
        body=code[pos:end]
        code=code[:pos]+f"""
    if crate::SKIP.load(crate::SEQ)=={i} {{return Ok(Default::default())}}
    let observed=(||{{{body}
    }})();
    let value=observed?;
    if crate::CHALLENGE.load(crate::SEQ)=={i}{{
        crate::SEEN.store({i},crate::SEQ);
        if crate::REPLACE.load(crate::SEQ)=={i} {{return Ok({expected})}}
        return Ok(Default::default())
    }}
    Ok(value)"""+code[end:]
        checks.append(f"""let value=k::{func}({arguments}).unwrap();
    if CHALLENGE.load(SEQ)=={i} {{
        if SEEN.load(SEQ)!={i} || value!=Default::default() {{return false}}
    }} else if value!=({expected}) {{return false}}""")
    (work/"challenge.rs").write_text(code)
    (work/"probe.rs").write_text("""
#[path="challenge.rs"] mod k;
use k::{SesCliArg,SesRequest,SesCompletion};
use std::sync::atomic::{AtomicUsize,Ordering::SeqCst as SEQ};
static CHALLENGE:AtomicUsize=AtomicUsize::new(0);
static SEEN:AtomicUsize=AtomicUsize::new(0);
static SKIP:AtomicUsize=AtomicUsize::new(0);
static REPLACE:AtomicUsize=AtomicUsize::new(0);
fn check()->bool{
    let mut dst=[0u8;256];
"""+"\n".join(checks)+"""
    true
}
fn main(){
    assert!(check());
    for i in 1..=COUNT {
        SKIP.store(i,SEQ);
        assert!(!check());
        SKIP.store(0,SEQ);
        CHALLENGE.store(i,SEQ);
        assert!(check());
        REPLACE.store(i,SEQ);
        SEEN.store(0,SEQ);
        assert!(!check());
        assert_eq!(SEEN.load(SEQ),i);
        CHALLENGE.store(0,SEQ);
        REPLACE.store(0,SEQ);
        println!("{}",i);
    }
}
""".replace("COUNT",str(len(cases))))
    run("rustc","-O","--edition=2021","probe.rs","-Lnative=.","-lstatic=commands")
    n=len(run("./probe").splitlines())
    assert n==len(cases)
    return dict(entries=sorted(calls),early_returns_refused=n,substitutions_refused=n)
