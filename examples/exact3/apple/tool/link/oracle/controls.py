"""Build both implementations of each installed entry in one disposable test crate.

Run the compiled variants one at a time. A substitution must produce
the unmodified answers AND fail the return audit at that entry alone.
"""
from pathlib import Path
import hashlib, json, os, re, subprocess
import integrate

WATCH=r'''
pub(crate) mod watch {
    use std::cell::{Cell,RefCell};
    thread_local! {
        static RETURNS: Cell<u64> = const { Cell::new(0) };
        static ENTRIES: RefCell<Vec<(&'static str,bool)>> = const {RefCell::new(Vec::new())};
    }
    pub fn returned(){ RETURNS.with(|n| n.set(n.get()+1)); }
    pub fn start()->u64 { RETURNS.with(Cell::get) }
    pub fn finish(name:&'static str,before:u64){
        ENTRIES.with(|v|v.borrow_mut().push((name,start()>before)));
    }
    pub fn check(){
        ENTRIES.with(|v|{
            let seen=v.borrow();
            let missing:std::collections::BTreeSet<_>=seen.iter()
                .filter_map(|&(name,ok)| (!ok).then_some(name)).collect();
            std::fs::write(std::env::var_os("LINK_TRACE").unwrap(),serde_json::to_vec(&*seen).unwrap()).unwrap();
            assert!(missing.is_empty(),"missing K return {missing:?}");
        });
    }
}
'''
FUNCTION=re.compile(r'^(?P<indent> *)pub(?:\(super\))? fn (?P<name>\w+)\([^{]*?\{(?P<body>.*?)^(?P=indent)\}$',re.M|re.S)

def entries(path,original):
    raw=path.read_text()
    old={m["name"]:m["body"] for m in FUNCTION.finditer(original)}
    seen=set()
    def variant(m):
        name=m["name"]
        if name not in old:
            assert name=="bytes", name
            return m[0]
        seen.add(name)
        # Each entry has a separately compiled original body. Each run
        # substitutes exactly one. Measure returns in its own dynamic scope.
        guard='crate::build::swift_link::watch'
        head=m[0][:m.start("body")-m.start()]
        return head+f'''
            let before={guard}::start();
            let answer=if std::env::var("LINK_BYPASS").as_deref()==Ok("{name}") {{
                (|| {{ {old[name]} }})()
            }} else {{
                (|| {{ {m["body"]} }})()
            }};
            {guard}::finish("{name}",before);
            answer
        }}'''
    path.write_text(FUNCTION.sub(variant,raw))
    assert seen==set(old), (seen,set(old))
    return seen

def extras(stock):
    decl=stock.split("pub(super) struct SwiftLinkInputs")[1].split("\n}")[0]
    fields=[]
    for key,ty in re.findall(r"pub (\w+): (.*),",decl):
        if ty=="bool": val="false"
        elif ty.startswith("Option<"): val="None"
        else: val={"&'a str":'""',"&'a Path":"&absent","&'a contract::Manifest":"&manifest",
            "&'a core_product::Selected":"&selected","&'a BTreeMap<String, String>":"&worlds",
            "&'a [String]":"&[]","Options":"Options{simulator:true,development:false,reference:false}"}[ty]
        fields.append(f"{key}:{val}")
    return '''
    let absent=dir.path().join("missing");
    let selected=core_product::Selected::of(&BuildAction::Link);
    let worlds=BTreeMap::new();
    let inputs=SwiftLinkInputs{'''+",".join(fields)+'''};
    // The parent of Bridge.h is absent. No compiler child is started.
    let link=compile_and_link(&inputs,vec![],BuildAction::Link).unwrap_err();
    let seed=paths::build_scroll_only_automation_seed("missing",Path::new("/")).unwrap_err();
    let extra=format!("{link}\\n{seed}").replace(dir.path().to_str().unwrap(),"$DIR");
    fs::write(std::env::var_os("LINK_EXTRA").unwrap(),extra).unwrap();
    watch::check();
'''

def controls(work,run):
    src=integrate.tool/"src/build"
    original=integrate.source/"src/build"
    stock=(original/"swift_link.rs").read_text()
    swift=src/"swift_link.rs"
    generated=(work/"abi/link.rs").read_text()
    token="LaserError::from_status(st)?;"
    assert token in generated
    (work/"traced.rs").write_text(generated.replace(token,token+"crate::build::swift_link::watch::returned();"))
    try:
        integrate.install()
        # Lock the reviewed production bodies as well: a dead K call
        # followed by a stock return must not be accepted as a forwarding body.
        fingerprint={name:hashlib.sha256((src/name).read_bytes()).hexdigest() for name in ("swift_link.rs","paths.rs")}
        for name in ["facts.rs","verify.rs"]:
            fingerprint[name]=hashlib.sha256((work/name).read_bytes()).hexdigest()
        assert json.loads(Path("oracle/adapter-hashes.json").read_text())==fingerprint,fingerprint
        names=entries(swift,stock)|entries(src/"paths.rs",(original/"paths.rs").read_text())
        helpers=stock[stock.index("fn select_piece("):stock.index("/// Embed Simulator")]
        tests=Path("oracle/harvest.rs").read_text().rstrip()
        assert tests.endswith("}")
        swift.write_text(swift.read_text().replace('/abi/link.rs','/traced.rs')+WATCH+helpers+
             "\n#[cfg(test)] mod link_oracle {\n"+tests[:-1]+extras(stock)+"\n}\n}\n")
        output=run("cargo","test","--offline","--locked","-p","exact-apple-tool","--lib","--no-run","--message-format=json",cwd=integrate.tree)
        artifacts=[json.loads(s) for s in output.splitlines() if s.startswith("{")]
        exe,=[a["executable"] for a in artifacts if a.get("executable") and a["target"]["name"]=="exact_apple_tool"]
        resp=work/"control-vectors.json"
        trace=work/"trace.json"
        extra=work/"control-errors.txt"
        cases=Path("oracle/vectors.json").read_bytes()
        refused={}
        for entry in [""]+sorted(names):
            for p in [resp,trace,extra]: p.unlink(missing_ok=True)
            env=dict(os.environ,LINK_VECTORS=str(resp),LINK_EXTRA=str(extra),LINK_TRACE=str(trace),LINK_BYPASS=entry,
                EXACT_HOURLY_PREBUILT="cache:apple-device cache:apple-simulator",
                EXACT_HOURLY_PRODUCTS=str(work/"fixtures/run/products"))
            child=subprocess.run([exe,"link_oracle::harvest_link"],cwd=integrate.tool,env=env,capture_output=True,text=True)
            log=child.stdout+child.stderr
            assert trace.exists() and resp.read_bytes()==cases,(entry,log[-1400:])
            observed=json.loads(trace.read_text())
            assert set(name for name,_ in observed)==names,(names,observed)
            missed={name for name,ok in observed if not ok}
            if entry:
                assert child.returncode and "missing K return" in log and missed=={entry},(entry,log[-1300:])
                assert extra.read_bytes()==ref,entry
                refused[entry]=sum(name==entry for name,_ in observed)
            else:
                assert child.returncode==0 and not missed,log[-1400:]
                ref=extra.read_bytes()
        return dict(entries=len(names),refused=len(refused),substitutions=refused)
    finally:
        integrate.restore()
