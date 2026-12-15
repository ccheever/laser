from run import suite,workspace
from pathlib import Path

def bypass(label,link):
    root=workspace(label)/"layout/block/src"
    probe=Path("controls/oracle/store.rs").read_text()
    if link:
        probe+="fn access(s:&mut Store,op:u32,n:NodeKey,v:u32)->Option<LayoutUnit>{s.visit(op,n,v)}"
    else:
        probe+="""fn access(s:&mut HashMap<NodeKey,LayoutUnit>,op:u32,n:NodeKey,v:u32)->Option<LayoutUnit>{
            match op{0=>s.get(&n).copied(),1=>s.insert(n,LayoutUnit::from_raw(v as i32)),_=>s.remove(&n)}
        }"""
    with (root/"clamp.rs").open("a") as out:out.write("\n"+probe+"\n")
    entries=[
        ("button","button_call","return [0;16];",["--test","features","painted_button_incremental_layout_equals_fresh"]),
        ("button_scope","scope_call","return [0;16];",["--lib","label_scope_reads_each_ancestor_and_descendant_once"]),
        ("clamp","clamp_call","return [0;16];",["--test","features","a_clamp_below_a_wrapper_is_refused_fresh_and_after_an_edit"]),
        ("clamp","visit","return None;",["--lib","clamped_path_with_reused_indices"]),
        ("clamp","migrate","return true;",["--lib","clamped_path_with_reused_indices"])]
    results={}
    for file,entry,patch,selection in entries:
        p=root/(file+".rs")
        original=p.read_text()
        results[entry]={}
        for skip in ("false","true"):
            bad=bool(link) and skip=="true"
            if bad:
                i=original.index("{",original.index("fn "+entry+"("))+1
                p.write_text(original[:i]+patch+original[i:])
            stats,output=suite(label,"block",link,selection,expect_failure=bad)
            assert stats["passed"]+stats["failed"]==1
            if bad:assert b"panicked at" in output
            results[entry][skip]=stats["passed"]
        if link:p.write_text(original)
    return results
