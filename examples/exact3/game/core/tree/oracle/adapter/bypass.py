"""Instrument the generated safe ABI in scratch. No shipping source changes."""
from pathlib import Path
import os, re, subprocess

# Returning an empty value is a plausible bypass of each of these effects.
# Require a named failure of the original Rust case, never a build failure.
NEGATIVES = {
    "gc_world_set_parent": "lists::a_cycle_a_dead_entity",
    "gc_tree_check": "history::a_load_refuses_each",
    "gc_tree_relation": "history::a_load_refuses_each",
    "gc_tree_decode": "history::a_load_refuses_each",
    "gc_tree_tick": "work::a_tick_propagates",
    "gc_tree_report": "breaks::a_teleport_breaks",
    "gc_tree_restore": "history::a_save_keeps",
    "gc_tree_scan": "work::a_tick_propagates",
    "gc_tree_placement": "subtrees::changed_subtrees_reports",
    "gc_tree_compose": "compose::a_world_pose_is",
    "gc_tree_root": "work::compositions_are",
    "gc_tree_union": "subtrees::changed_subtrees_yields",
    "gc_tree_message": "lists::a_cycle_a_dead_entity",
}

def instrument(game):
    src=game/"core/src"
    used=set()
    for path in [src/"hier.rs",*(src/"hier").glob("*.rs")]:
        used.update(re.findall(r"\bk::(gc_\w+)\(",path.read_text()))
    assert set(NEGATIVES)<=used
    expected=set(Path(__file__).with_name("entries.txt").read_text().splitlines())
    assert used==expected, sorted(used^expected)
    abi=Path("abi/tree.rs").read_text()
    for name in sorted(used):
        pat=r"(?m)^pub fn "+name+r"\([^\n]*\{\n"
        bypass="Default::default()"
        if name=="gc_world_set_parent":
            bypass="GcParentRefused { code: 7, ..Default::default() }"
        code=f'''    static FIRST: std::sync::Once = std::sync::Once::new();
    if super::tree_skip("{name}") {{return Ok({bypass});}}
'''
        abi,n=re.subn(pat,lambda m:m[0]+code,abi)
        assert n==1,name
        needle="    LaserError::from_status(st)?;"
        at=abi.index(needle,abi.index("pub fn "+name+"("))+len(needle)
        abi=abi[:at]+f'\n    FIRST.call_once(|| super::tree_hit("{name}"));'+abi[at:]
    abi+='''
fn tree_skip(name: &str) -> bool {
    static SKIP: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    SKIP.get_or_init(|| std::env::var("TREE_SKIP").unwrap_or_default()) == name
}
fn tree_hit(name: &str) {
    if let Some(dir) = std::env::var_os("TREE_HITS") {
        std::fs::write(std::path::PathBuf::from(dir).join(name), []).unwrap();
    }
}
'''
    hits=Path.cwd()/"hits"
    hits.mkdir(exist_ok=True)
    for path in hits.glob("gc_*"):
        path.unlink()
    os.environ.pop("TREE_SKIP",None)
    os.environ["TREE_HITS"]=str(hits)
    Path("instrumented.rs").write_text(abi)
    return used

def check(game,cases):
    env=os.environ.copy()
    env.pop("TREE_HITS")
    refused=[]
    for name,part in NEGATIVES.items():
        case,=[c for c in cases if c.startswith("hier::"+part)]
        env["TREE_SKIP"]=name
        cmd=["cargo","test","--offline","--locked","-p","exact-game-core","--test","suite","--",case,"--exact"]
        result=subprocess.run(cmd,cwd=game,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=180)
        Path(name+".log").write_text(result.stdout)
        if not result.returncode or f"test {case} ... FAILED" not in result.stdout:
            print(result.stdout[-1600:])
            raise RuntimeError(f"unconfirmed bypass of {name} in {case}")
        refused.append(dict(skipped=name,case=case,command=" ".join(cmd)))
        print("rejected bypass",name,flush=True)
    return refused
