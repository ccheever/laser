"""Compile stock and instrumented adapter probes in the disposable workspace."""
import os, re, shutil, subprocess
from pathlib import Path

here = Path(__file__).resolve().parent
s = Path(os.environ["S"])
root = s/"integration"
src = root/"route/src"
probe = root/"route/tests/forwarding.rs"
stock = Path(os.environ["R"])/"route"
# Results for early returns need not differ from stock. AF1 deliberately
# computes the correct answer, so only the missing K call can catch it.
early = {
    "canonical": "exact_location::url::canonical(a)",
    "Table.pattern_index": "PatternIndex{image:vec![],fallback:None}",
    "stack": "&[]", "depth": "0", "SplitSpec.is_open": "false",
    "ViewportGeometry.width_class": "WidthClass::Compact",
    "active_split_layout": "ActiveSplitLayout{columns:vec![],placeholder:None,active_start:0,active_end:0}",
}
for names, value in [
    ("location_of fragment_of encode_uri_component search_param Entry.location", "String::new()"),
    ("encode_route_segment Table.path", "Ok(String::new())"),
    ("Table.check validate_restored","Ok(())"),
    ("fragment_id protocol_location_of Params.insert Params.get PatternIndex.lookup Table.matches Table.matches_pattern CheckedTable.matches CheckedTable.matches_pattern CheckedTable.index_named top", "None"),
    ("Table.param_names Table.tab_names Table.chain Table.pattern_indices params compute_column_rects project_stacks project_stacks_for_width project_stacks_for_viewport", "vec![]"),
    ("CheckedTable.new CheckedTable.observed", 'Err(CheckError{code:String::new(),route:0,message:String::new()})'),
    ("CheckedTable.launch Router.launch Router.launch_rooted replace_entity back dismiss_group dismiss", "(Router::default(),None)"),
    ("ViewportGeometry.default ViewportGeometry.with_hinge ViewportGeometry.with_separating_hinge ViewportGeometry.from_width_class","Self::new(0,false)"),
]:
    early.update(dict.fromkeys(names.split(),value))
verbs = "root open push replace reset select go".split()
expected = set(early) | set(verbs)
names = re.findall(r'probe!\(\s*"([^"]+)"',(here/"probes.rs").read_text())
assert len(names)==len(expected) and set(names)==expected
def run(name):
    out = s/(name+".txt")
    # Apply the cfg to the test target only, leaving all dependencies cached.
    env = dict(os.environ, CARGO_TARGET_DIR=str(s/"integrated-target"), ROUTE_TRANSCRIPT=str(out))
    cmd=["cargo","test","--offline","--locked","-p","exact-route","--test","forwarding"]
    subprocess.run(cmd,cwd=root,env=env,check=True)
    return out.read_bytes()

def instrument():
    binding = src/"route.rs"
    text,n = re.subn(r'(?m)^pub fn route_\w+\(.*\{\s*$',r'\g<0>\ncrate::HITS.store(1,crate::Ordering::Relaxed);',binding.read_text())
    assert n==7,n
    binding.write_text(text)
    for file in ["lib.rs","project.rs"]:
        path=src/file
        text=path.read_text()
        for key,answer in early.items():
            scope,_,fn=key.rpartition(".")
            if (scope in ("ViewportGeometry","SplitSpec") or fn.startswith(("compute_","project_","active_"))) != (file=="project.rs"):
                continue
            start=text.index("impl "+("Default for " if fn=="default" else "")+scope+" {") if scope else 0
            match=re.search(r"\bfn "+fn+r"\b[^{}]*\{",text[start:])
            assert match,key
            at=start+match.end()
            text=text[:at]+'\nif crate::skip("'+key+'") { return '+answer+'; }\n'+text[at:]
        if file=="lib.rs":
            assert "transition(t,r," in text
            text=text.replace("transition(t,r,", "if crate::skip(stringify!($f)){return (r,None);}\ntransition(t,r,")
            text+="""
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
        path.write_text(text)

try:
    shutil.copytree(stock/"src",src,dirs_exist_ok=True)
    (root/"route/build.rs").unlink(missing_ok=True)
    body=(here/"probes.rs").read_text()
    probe.write_text(body.replace("#[cfg(route_trace)]","#[cfg(any())]"))
    reference=run("stock-probes")
    subprocess.run(["python3",here/"install.py"],check=True)
    instrument()
    probe.write_text(body.replace("#[cfg(route_trace)]",""))
    actual=run("adapter-probes")
    assert actual==reference and len(actual.splitlines())==len(names)
    print(len(names),"adapter answers matched and early returns refused, including AF1")
finally:
    probe.unlink(missing_ok=True)
    subprocess.run(["python3",here/"install.py"],check=True)
