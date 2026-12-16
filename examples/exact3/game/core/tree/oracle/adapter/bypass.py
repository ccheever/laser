"""Instrument the generated safe ABI in scratch. No shipping source changes."""
from pathlib import Path
import os, re, subprocess

# Returning an empty value is a plausible bypass of each of these effects.
# Require a named failure of the original Rust case, never a build failure.
NEGATIVES = {
    "gc_tree_changed": "subtrees::changed_subtrees_reports",
    "gc_tree_despawn": "lists::a_despawn_takes",
    "gc_tree_charge": "work::compositions_are",
    "gc_tree_fault": "lists::seeded_a_set_parent",
    "gc_tree_next": "lists::two_thousand",
    "gc_tree_next_back": "lists::two_thousand",
    "gc_tree_sorted": "breaks::a_teleport_breaks",
    "gc_tree_start_over": "breaks::the_epochs",
    "gc_tree_stored_source": "history::a_save_keeps",
    "gc_tree_walk": "compose::a_world_pose_is",
    "gc_tree_write": "compose::a_world_pose_is",
    "gc_world_children": "lists::two_thousand",
    "gc_world_descendants": "lists::two_thousand",
    "gc_world_parent": "lists::two_thousand",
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
    "gc_read_epoch_slot": "breaks::a_teleport_breaks",
    "gc_tree_epoch_slot": "breaks::a_teleport_breaks",
    "gc_tree_codec_declare": "history::a_save_keeps",
    "gc_tree_codec_write": "history::a_save_keeps",
    "gc_tree_codec_read": "history::a_save_keeps",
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
        # Empty cursors and links must terminate even when the owner
        # was skipped. A zero handle is a live entity, not absence; a
        # zero presence mask (the default) is absence.
        bypass={
            "gc_world_set_parent":"GcParentRefused { code: 7, ..Default::default() }",
            "gc_world_pose_now":"u64::MAX",
            "gc_tree_root":"GcTreeRoot { status: 3, ..Default::default() }",
            "gc_tree_walk":"1",
        }.get(name,"Default::default()")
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
    let skipping=SKIP.get_or_init(|| std::env::var("TREE_SKIP").unwrap_or_default()) == name;
    if skipping {
        static MARK: std::sync::Once = std::sync::Once::new();
        MARK.call_once(|| tree_hit("bypassed"));
    }
    skipping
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
    expected=set(Path(__file__).with_name("entries.txt").read_text().splitlines())
    suite=Path(re.search(r"Running tests/suite\.rs \((.+)\)",Path("wide.log").read_text())[1])
    if not suite.is_absolute():
        suite=game/suite
    unit=Path(re.search(r"Running unittests src/lib.rs \((.+)\)",Path("core.log").read_text())[1])
    if not unit.is_absolute():
        unit=game/unit
    routes="read::route_tests::every_read_route_agrees_with_full_presentation"
    runs=Path.cwd()/"bypass"
    runs.mkdir(exist_ok=True)
    by_entry={}
    def invoke(case,skip=None):
        key=skip or case.replace("::","_")
        folder=runs/key
        folder.mkdir(exist_ok=True)
        for marker in folder.iterdir():
            marker.unlink()
        # The probe's edge sweep is compared in full by probe.compare.
        env=dict(os.environ,TREE_HITS=str(folder),TREE_EDGES="none")
        if skip:
            env["TREE_SKIP"]=skip
        cmd=[str(unit if case==routes else suite),case,"--exact","--include-ignored"] if case!="adapted" else [str(Path.cwd()/"adapted")]
        result=subprocess.run(cmd,cwd=game,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=180)
        (runs/(key+".log")).write_text(result.stdout)
        return result,{m.name for m in folder.iterdir()}

    # Prefer fast, directly relevant tests, then find a witness for every
    # other entry. A normal run must pass before its negative counts.
    selected={name:next(c for c in cases if c.startswith("hier::"+part))
              for name,part in NEGATIVES.items()}
    selected["gc_tree_dependency"]=routes
    selected["gc_tree_seeded_exit"]="adapted"
    # The probe describes the game (shape, about), loads Links rows saved
    # with other fields (the plan) and one with a broken flag (the text).
    for name in ("gc_tree_codec_what","gc_tree_codec_shape","gc_tree_codec_about","gc_tree_links_planned"):
        selected[name]="adapted"
    positive={}
    for case in dict.fromkeys([*selected.values(),"adapted",*sorted(cases)]):
        if case.startswith("hier_tests::"):
            continue
        result,hits=invoke(case)
        assert not result.returncode and (case=="adapted" or f"test {case} ... ok" in result.stdout),case
        positive[case]=result.stdout
        for name in hits:
            if name not in by_entry or selected.get(name)==case:
                by_entry[name]=case
        if by_entry.keys()==expected and all(c in positive for c in selected.values()):
            break
    assert by_entry.keys()==expected,expected-by_entry.keys()

    refused=[]
    for name,case in sorted(by_entry.items()):
        result,hits=invoke(case,name)
        assert "bypassed" in hits and name not in hits,(name,hits)
        # Reapply the same success and coverage criteria as the normal
        # check. Some operations (reset, resume) already return all zeros.
        if case=="adapted":
            wrong=result.returncode!=0 or result.stdout!=positive[case]
        else:
            wrong=bool(result.returncode and f"test {case} ... FAILED" in result.stdout)
            assert wrong or result.returncode==0,(name,result.stdout[-800:])
        if name not in {"gc_tree_reset", "gc_tree_resume"} and not wrong:
            raise RuntimeError(f"unconfirmed bypass of {name} in {case}")
        command="./adapted" if case=="adapted" else ("core-unit " if case==routes else "suite ")+case+" --exact --include-ignored"
        refused.append(dict(skipped=name,case=case,command=command,detected="result" if wrong else "missing call"))
        print("rejected bypass",name,refused[-1]["detected"],flush=True)
    return refused


if __name__=="__main__":
    import json
    here=Path(__file__).resolve().parent
    os.environ.pop("TREE_SKIP",None)
    cases=(here.parent/"cases.txt").read_text().splitlines()
    results=check(Path.cwd()/"integrated/game",cases)
    Path("bypass.json").write_text(json.dumps(results,indent=2)+"\n")
