"""Exercise every emitted queue entry after dispatch as well as before it.

Change the return word *after* the native call. Every comparison must
notice the challenge. Then make the oracle adapter substitute the actual
Rust answer after dispatch. The independent return check must catch it
even though a comparison of final outputs alone would pass.
"""
from pathlib import Path
import json, re, sys
sys.path.insert(0,str(Path("../oracle").resolve()))
import group as g

run=g.run
checked=[]

def binding(text):
    def mark(m):
        entry=m[1]
        return m[0].replace("Ok(out_ret)",f'''if std::env::var("GV_CHALLENGE").as_deref()==Ok("{entry}") {{out_ret ^= 1;}}
    Ok(out_ret)''')
    return re.sub(r'(?ms)^pub fn (gv_queue_\w+)\([^\n]+\{.*?^\}',mark,text)

def fixture(text):
    prelude=r"""
macro_rules! queue_result {
    ($call:expr,$value:expr,$rust:expr,$row:ident,$answer:expr) => {{
        let observed=$value;
        let entry=$call.trim_end_matches("_trace");
        let routed=if std::env::var("GV_SUBSTITUTE").as_deref()==Ok(entry) {
            $row.copy_from_slice(&$answer);
            $rust
        }else{observed};
        assert_eq!(routed,observed,"substituted Rust answer {}",entry);
        routed
    }}
}
"""
    text=text.replace('let code = bridge::$call(&mut actual).unwrap();',
        'let code = queue_result!(stringify!($call),bridge::$call(&mut actual).unwrap(),status,actual,expected);')
    return prelude+text

def controlled(args,name,allowed=(0,),env=None):
    if name in ("binding","bridge"):
        p=g.S/"bridge.rs"
        p.write_text(binding(p.read_text()))
    if name=="cargo":
        p=g.S/"gpu/vulkan/tests"/(args[args.index("--test")+1]+".rs")
        p.write_text(fixture(p.read_text()))
    result=run(args,name,allowed,env)
    if name.startswith("skip-gv_queue_"):
        entry=name[5:]
        for kind,why in [("challenge","differential "),("replace","substituted Rust answer ")]:
            options={"GV_CHALLENGE":entry}
            if kind=="replace": options["GV_SUBSTITUTE"]=entry
            label=kind+"-"+entry
            run(args,label,(101,),options)
            assert why+entry in (g.S/(label+".log")).read_text(),label
        checked.append(entry)
    return result

g.run=controlled
if __name__=="__main__":
    g.main()
    if g.mode!="test":
        p=Path("evidence.json")
        d=json.loads(p.read_text())
        assert checked==d["native"]["bypasses_refused"]
        d["native"]["substitutions_refused"]=checked
        p.write_text(json.dumps(d,indent=2)+"\n")
