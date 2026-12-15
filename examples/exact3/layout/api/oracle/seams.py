"""Build the published sibling modules and exercise real directory loans."""
from pathlib import Path
import hashlib
import json
import os
import re
import shutil
import struct
import subprocess

from run import LASER, OUT, build, join, run, verify
from storage.typed import fixture


def stock_test(trace):
    # Replay the first allocation, replacement, removal, second miss and
    # reuse in all three arms. Both release products also run the full trace.
    rows=list(struct.iter_unpack("<10I",trace.read_bytes()[:12*40]))
    assert len(rows)==12 and {r[0] for r in rows}=={20,23,24}
    lines=["pub fn test_la_stock_slots() -> bool:",
           "\tvar src: FixedArray[u32, 72]=fixed_new()",
           "\tvar dst: FixedArray[u32, 48]=fixed_new()",
           "\tvar meta: FixedArray[u64, 161]=fixed_new()",
           "\tvar pool: FixedArray[u64, 4096]=fixed_new()"]
    for i,row in enumerate(rows):
        lines.extend(f"\tsrc[{6*i+j}]={w}" for j,w in enumerate(row[:6]) if w)
    lines.append("\tif la_slot_trace(src: src.as_slice(), edit dst: dst.as_mut_slice(), edit meta: meta.as_mut_slice(), edit pool: pool.as_mut_slice())!=12: return false")
    for i,row in enumerate(rows):
        lines.extend(f"\tif dst[{4*i+j}]!={w}: return false" for j,w in enumerate(row[6:]))
    return "\n".join(lines+["\treturn true",""])


def tree_test():
    words=list(map(int,Path("oracle/storage/tree.txt").read_text().split()))
    assert len(words)==23*4
    lines=[Path("oracle/storage/tree_tests.lsrk").read_text(),
           "pub fn test_la_stock_tree_keys() -> bool:",
           f"\tvar trace: FixedArray[u32, {len(words)}]=fixed_new()"]
    lines.extend(f"\ttrace[{i}]={w}" for i,w in enumerate(words) if w)
    lines.append("\treturn la_tree_trace(trace.as_slice())")
    return "\n".join(lines)+"\n"


def cli_test():
    words=list(map(int,Path("oracle/storage/layout_cli.txt").read_text().split()))
    assert len(words)==54
    files=["shared/layout_callbacks.lsrk","oracle/storage/cli_words.lsrk",
           "oracle/storage/cli_measure.lsrk","oracle/storage/layout_cli_tests.lsrk"]
    lines=[Path(path).read_text() for path in files]
    lines+=["pub fn test_la_cli_layout() -> bool:", "\tvar trace: FixedArray[u32, 54]=fixed_new()"]
    lines.extend(f"\ttrace[{i}]={w}" for i,w in enumerate(words) if w)
    lines+=["\tif not la_trial_layout(display: LA_DISPLAY_BLOCK, base: 0, trace: trace.as_slice()): return false",
            "\tif not la_trial_layout(display: LA_DISPLAY_FLEX, base: 18, trace: trace.as_slice()): return false",
            "\treturn la_trial_layout(display: LA_DISPLAY_GRID, base: 36, trace: trace.as_slice())"]
    return "\n".join(lines)+"\n"


def check():
    folder=OUT/"shared"
    folder.mkdir(exist_ok=True)
    inputs=sorted(Path("shared").glob("*.lsrk"))
    digests={str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in inputs}
    for path in inputs:
        shutil.copyfile(path,folder/path.name)
    source=folder/"published.lsrk"
    trace=fixture(folder)
    # Keep one import per sibling when several clients name the same record.
    imports={}
    bodies=[]
    for path in (p for p in inputs if p.name.endswith("_tests.lsrk")):
        for line in path.read_text().splitlines():
            if line.startswith("from "):
                prefix,names=line.split(" import ")
                imports.setdefault(prefix,set()).update(names.split(", "))
            else:
                bodies.append(line)
    header=[prefix+" import "+", ".join(sorted(names)) for prefix,names in imports.items()]
    tests="\n".join(header+bodies)+"\n"+stock_test(trace)+Path("oracle/storage/bookmark_tests.lsrk").read_text()
    tests+="\n"+Path("oracle/storage/cache_tests.lsrk").read_text()
    tests+="\n"+Path("oracle/storage/patch_tests.lsrk").read_text()
    tests+="\n"+tree_test()
    tests+="\n"+Path("oracle/storage/memo_tests.lsrk").read_text()
    tests+="\n"+Path("oracle/storage/frame_tests.lsrk").read_text()
    tests+="\n"+Path("oracle/storage/solver_tests.lsrk").read_text()
    tests+="\n"+Path("oracle/storage/style_tests.lsrk").read_text()
    tests+="\n"+Path("oracle/storage/receipt_tests.lsrk").read_text()
    tests+="\n"+Path("oracle/storage/leaf_save_tests.lsrk").read_text()
    tests+="\n"+Path("oracle/storage/fields_tests.lsrk").read_text()
    tests+="\n"+Path("shared/constructors.lsrk").read_text()
    tests+="\n"+cli_test()
    # Read unmodified producer declarations. The production join checks
    # their full modules. Focus the consumer here on the borrowed rows.
    reads=[Path("tree/job_tree.lsrk").read_text().split("@export_abi",1)[0]]
    reads.extend(Path(path).read_text() for path in ["tree/heap.lsrk","tree/storage.lsrk","leaf/table.lsrk"])
    for path,names in [
            ("tree/order",("la_tree_child",)),
            ("tree/undo",("LaRemovedNode","la_simple_tree_orphan_children","la_simple_tree_restore_children",
                          "la_tree_orphan_end","la_tree_rewind_start")),
            ("tree/fields",("la_tree_copy_text",)),
            ("tree/admission",("la_tree_classify","la_tree_classify_stored")),
            ("jobs/cold",("LaSolverRegistry","la_solver_registry_new","la_solver_registry_factory",
                          "la_solver_registry_with_guarded_configured_factory")),
            ("jobs/scheduler",("LaLayoutJob","la_job_none","la_layout_job_new","LaJobFrame",
                               "la_job_frame_push","la_job_frame_top","la_job_frame_pop","la_job_frame_charge")),
            ("jobs/dispatch",("la_job_begin_diff",)),
            ("scene/receipt",("LA_SCENE_NONE","LaReceiptDiffJob","la_receipt_diff_job_new","la_receipt_diff_job_keep",
                              "la_receipt_diff_job_kept","la_receipt_diff_job_drop","la_scene_job_read","la_scene_job_write","la_scene_job")),
            ("graph/lifetime",("LA_GRAPH_NONE","LA_GRAPH_FRAGMENT","la_graph_pair","la_graph_find","la_graph_allocate",
                               "la_fragment_arena_retain","la_graph_room","la_graph_append","la_fragment_arena_release")),
            ("graph/cache",("la_graph_match","LaGraphHit","la_node_cache_lookup")),
            ("txn/incremental",("LA_TXN_CHAIN","LA_TXN_PATCH")),
            ("txn/undo",("la_txn_patch_request",)),
            ("graph/values",("LA_NO_LEAF_UNIT","la_leaf_memo_empty","la_graph_bit")),
            ("leaf/metrics",("LaLeafReply","la_leaf_fixed_pair"))]:
        producer=Path(path+".lsrk").read_text()
        for name in names:
            block,=re.findall(r"^(?:pub fn|fn|const|record) "+name+r"\b[^\n]*\n(?:\t[^\n]*\n)*",producer,re.M)
            reads.append(block)
    source.write_text(tests+"\n"+"\n".join(reads)+"\n"+join(["leaf/memo.lsrk","observe/observe.lsrk","observe/index.lsrk",
        "oracle/storage/slots.lsrk","oracle/storage/bookmarks.lsrk"]))
    names=re.findall(r"^pub fn (test_la_\w+)\(",tests,re.M)
    control=json.loads(run(LASER,"test",source,"--target=native64","--json",capture=True))
    assert control["ok"] and control["passed"]==len(names)>0 and control["fuel_exhausted"]==0
    result={"files":digests,"tests":names,"arms":control["arms"]}
    for target in ["native64","wasm32"]:
        result[target]=verify(source,target)
    module=folder/"published.wasm"
    build(source,"wasm32",["-o",module])
    run("node","oracle/guards.mjs",module)
    count=int(run("node","oracle/storage/slots.mjs",module,trace,*names,capture=True))
    build(source,"native64",["--emit-abi",folder,"--static-lib",folder/"libpublished.a"])
    run("rustc","--edition=2024","-Copt-level=3",f"-Lnative={folder}","-lstatic=published",
        "oracle/storage/slots.rs","-o",folder/"reader",env={**os.environ,"LA_SLOT_BINDING":str(folder/"published.rs")})
    assert int(run(folder/"reader",trace,capture=True))==count>0
    result["stock_pages"]=count
    result["stock_cli_frames"]=len(Path("oracle/storage/layout_cli.txt").read_text().splitlines())
    result["stock_tree"]=len(Path("oracle/storage/tree.txt").read_text().splitlines())
    # Mutate the consumer. A skipped exchange and a forged read must
    # each break the stock replay, even with an intact page directory.
    # Give each faulty consumer its own copy of the changed helper
    # and its witness. Keep the unmodified controls in this same run.
    # This avoids recompiling all the unrelated K modules per fault.
    text=source.read_text()
    functions=re.findall(r"^((?:pub )?fn (\w+)\([^\n]*\n(?:\t[^\n]*\n)*)",text,re.M)
    blocks={name:body for body,name in functions}
    mutated=[]
    witnesses={}
    for label,needle,wrong,witness in [
            ("skip_exchange",r"let code=la_value_exchange\([^\n]+", "let code: u32=1","test_la_stock_slots"),
            ("replace_read",r"if not la_value_read\(slots:, words:, slot: as_u32\(token\)[^\n]+",
             "value[0]=0xffffffff","test_la_stock_slots"),
            ("skip_make",r"make: la_make_slot\)", "make: la_page_declined)", "test_la_stock_slots"),
            ("skip_orphan",r"restore: pass>=2", "restore: true", "test_la_shared_removed"),
            ("replace_generation", r"if key.index!=trace", "key.generation=0\n\t\tif key.index!=trace", "test_la_stock_tree_keys"),
            ("replace_frame", r"continuation: f.handle, kind: f.kind", "continuation: 0, kind: f.kind", "test_la_shared_job_frames"),
            ("replace_factory", r"let configured=la_factory_load.*", "let configured=la_factory_absent()", "test_la_shared_factory"),
            ("replace_step", r"step: la_stack_parent\)", "step: la_stack_child)", "test_la_solver_stack"),
            ("skip_measure",r"if not la_layout_measure_with\(request: input.as_slice\(\), edit metrics:, measure: cli_layout_measure\): return false",
             "metrics.width=0", "test_la_cli_layout"),
            ("replace_offset",r"y=a.height\n\s+height=a.height\+b.height", "y=a.height+1\n\t\t\t\t\theight=a.height+b.height", "test_la_cli_layout"),
            ("replace_restore",r"let action=la_source_action.*","let action: u32=LA_LEAF_REMOVE","test_la_shared_leaf_save"),
            ("skip_retain", r"if not la_fragment_arena_retain\(edit slots:, id:\): return false",
             "if false: return false", "test_la_shared_receipt"),
            ("replace_style", r"let restored=la_tree_read_box_style.*", "let restored=la_tree_init_box_style()", "test_la_shared_styles"),
            ("replace_memo", r"last_h: cell.last.height", "last_h: 0", "test_la_saved_leaf_memo"),
            ("skip_counter", r"op: 20, node: key, edit reply: result", "op: 23, node: key, edit reply: result", "test_la_patch_counter_rollback"),
            ("replace_cache", r"let hit=la_node_cache_lookup.*", "let hit=LaGraphHit(present: true, fragment: 0, proof: 3)", "test_la_saved_cache_planes"),
            ("replace_overlay", r"dst\[i\]=cursor.child", "dst[i]=0", "test_la_saved_cold_view")]:
        assert len(re.findall(needle,text))==1, label
        changed,=[name for name,body in blocks.items() if re.search(needle,body)]
        copies={name:name+"_"+label for name in {changed,witness}}
        for name in sorted(copies):
            body=re.sub(needle,wrong,blocks[name])
            for old,new in copies.items():
                body=re.sub(r"\b"+old+r"\b",new,body)
            mutated.append(body)
        witnesses[label]=copies[witness]
    path=folder/"substitutions.lsrk"
    path.write_text(text+"\n"+"\n".join(mutated))
    proc=subprocess.run([LASER,"test",path,"--target=native64","--json"],capture_output=True,text=True)
    if not proc.stdout:
        raise RuntimeError(proc.stderr)
    checked=json.loads(proc.stdout)
    assert proc.returncode and checked["failed"]==len(witnesses) and checked["passed"]==len(names),checked
    assert checked["fuel_exhausted"]==0 and {f["test"] for f in checked["failures"]}==set(witnesses.values()),checked
    assert all(f["pilot"]=="Ok(0)" and f["o3_success"] and f["checked_success"] for f in checked["failures"]),checked
    result["bypasses_rejected"]=list(witnesses)
    print("shared modules",len(names),"tests and",count,"stock page operations",flush=True)
    return result


if __name__=="__main__":
    print(json.dumps(check()))
