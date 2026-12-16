"""Build each forwarding fault in scratch and compare the actual calls with stock."""
import hashlib, json, os, re, shutil, subprocess
from pathlib import Path

here = Path(__file__).resolve().parent
s = Path(os.environ["S"])
root = s/"integration"
src = root/"route/src"
probe = root/"route/tests/forwarding.rs"
stock = Path(os.environ["R"])/"route"
env = dict(os.environ, CARGO_TARGET_DIR=str(s/"integrated-target"))
files = ["lib.rs","project.rs"]
original = {file:(here/file).read_text() for file in files}
reviewed = json.loads((here/"reviewed.json").read_text())

def approved(sources):
    # Matching answers and call counts alone cannot detect a discarded K
    # result. Bind the review of forwarding and ownership to these bodies.
    return {file:hashlib.sha256(text.encode()).hexdigest()
            for file,text in sources.items()} == reviewed

def entries():
    # Enumerate from the adapter, leaving only constructors, projections
    # of stored fields, borrowed iterators and counter reads out of scope.
    glue={"Params.new","Params.len","Params.is_empty","Params.iter",
          "PatternIndex.fallback","TableWork.counts","ViewportGeometry.new"}
    for file,text in original.items():
        scope=""
        for m in re.finditer(r"(?m)^impl (?:Default for )?(\w+) \{|^}|^ *(?:pub (?:const )?fn (\w+)|fn (default))\b",text):
            if m[0]=="}":
                scope=""
            elif m[1]:
                scope=m[1]+"."
            else:
                key=scope+(m[2] or m[3])
                if key not in glue:
                    yield key,(file,text.index("{",m.end())+1)
    for verb in re.search(r"verb!\(([^)]+)\)",original["lib.rs"])[1].split(", "):
        yield verb,("lib.rs",original["lib.rs"].index("transition(t,r,"))

def run(name):
    out = s/(name+".txt")
    cmd=["cargo","test","--offline","--locked","-p","exact-route","--test","forwarding"]
    subprocess.run(cmd,cwd=root,env=dict(env,ROUTE_TRANSCRIPT=str(out)),check=True)
    return out.read_bytes()

def answer(key,value):
    # Construct only this fixture's stock return value. The probe checks its
    # complete Debug transcript, including the public observation of opaque
    # handles. Borrowed results must point into the arguments.
    special={
        "canonical":"exact_location::url::canonical(a)",
        "Table.pattern_index":"PatternIndex{image:vec![],fallback:None}",
        "Params.get":"Some(&self.0[0].1)",
        "stack":"&r.tabs[0].stack", "top":"r.tabs[0].stack.last()",
        "ViewportGeometry.width_class":"WidthClass::"+value,
    }
    if key in special:
        return special[key]
    if key in ("CheckedTable.new","CheckedTable.observed"):
        return "Ok(Self{table,image:vec![],work:Default::default()})"
    if key not in ("Table.param_names","Table.tab_names","params"):
        value=re.sub(r'params: \{"id": ("[^"]*")\}',r'params: Params(vec![("id",\1)])',value)
        value=re.sub(r'"[^"]*"',lambda m:m[0]+".to_string()",value)
    value=value.replace(": [",": vec![").replace("presentation: Push","presentation: StackPresentation::Push")
    return ("vec!" if value.startswith("[") else "")+value

def inject(selected, late):
    sources=original.copy()
    for key in sorted(selected,key=lambda k:sites[k][1],reverse=True):
        file,at=sites[key]
        cond='true' if late else f'crate::skip("{key}")'
        if original[file][at:].startswith("transition(t,r,"):
            cond+=f' && stringify!($f)=="{key}"'
        call="let _=crate::k::route_regular(600).unwrap();" if late else ""
        code=f'\nif {cond} {{ {call} return {answers[key]}; }}\n'
        sources[file]=sources[file][:at]+code+sources[file][at:]
    return sources

def individual_builds():
    cmd=["cargo","build","--offline","--locked","-p","exact-route","--message-format=json"]
    output=subprocess.check_output(cmd,cwd=root,env=env,text=True)
    deps={}
    paths=set()
    for msg in map(json.loads,output.splitlines()):
        if msg["reason"]!="compiler-artifact":
            continue
        for name in msg["filenames"]:
            paths.add(Path(name).parent)
            if name.endswith(".rlib"):
                deps[msg["target"]["name"]]=name
    args=["rustc","--edition=2021","--crate-type=lib","--emit=metadata",
          "-o",str(s/"fault.rmeta"),str(src/"lib.rs")]
    for d in sorted(paths):
        args+=["-L","dependency="+str(d)]
    for dep in ["exact_location","serde","serde_json"]:
        args+=["--extern",dep+"="+deps[dep]]
    # A genuine K invocation followed by the Rust fixture answer. Type-check
    # a separate crate for each fault, then require the review gate to fail.
    for key in sites:
        changed=inject([key],True)
        for file,text in changed.items():
            (src/file).write_text(text)
        subprocess.run(args,cwd=root,check=True)
        assert not approved({f:(src/f).read_text() for f in files}),key
        print("discarded K result refused",key,flush=True)

def instrument():
    binding=src/"route.rs"
    text,n=re.subn(r'(?m)^pub fn route_\w+\(.*\{\s*$',r'\g<0>\ncrate::HITS.store(1,crate::Ordering::Relaxed);',binding.read_text())
    assert n==7,n
    binding.write_text(text)
    sources=inject(sites,False)
    sources["lib.rs"]+="""
static HITS:AtomicUsize=AtomicUsize::new(0);
static SKIP:std::sync::Mutex<&'static str>=std::sync::Mutex::new("");
fn skip(name:&str)->bool { *SKIP.lock().unwrap()==name }
pub fn trace_begin(name:&'static str) {
    *SKIP.lock().unwrap()=name;
    HITS.store(0,Ordering::Relaxed);
}
pub fn trace_end()->bool {
    *SKIP.lock().unwrap()="";
    HITS.load(Ordering::Relaxed)>0
}
"""
    for file,text in sources.items():
        (src/file).write_text(text)

sites=dict(entries())
body=(here/"probes.rs").read_text()
names=re.findall(r'probe!\(\s*"([^"]+)"',body)
assert len(names)==len(sites) and set(names)==set(sites),set(names)^set(sites)
try:
    shutil.copytree(stock/"src",src,dirs_exist_ok=True)
    (root/"route/build.rs").unlink(missing_ok=True)
    probe.write_text(body.replace("#[cfg(route_trace)]","#[cfg(any())]"))
    reference=run("stock-probes")
    answers={k:answer(k,v) for k,v in (line.split(" ",1) for line in reference.decode().splitlines())}
    subprocess.run(["python3",here/"install.py"],check=True)
    instrument()
    probe.write_text(body.replace("#[cfg(route_trace)]",""))
    actual=run("adapter-probes")
    assert actual==reference and len(actual.splitlines())==len(names)
    assert approved(original),"review changed adapter forwarding before accepting its outputs"
    subprocess.run(["python3",here/"install.py"],check=True)
    individual_builds()
    print(len(names),"adapter answers matched and early returns refused, including AF1")
finally:
    probe.unlink(missing_ok=True)
    subprocess.run(["python3",here/"install.py"],check=True)
