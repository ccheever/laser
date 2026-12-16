"""Test the public module graph without flattening or exposing arena loans."""
import hashlib
import json
from pathlib import Path
import shutil
import sys

from laser_tests import complete
from check import build, evidence, laser, root, run, wasm_linker


def verify(module, audit=False):
    wasm_linker()
    for source in Path("shared").glob("*.lsrk"):
        shutil.copyfile(source,build/source.name)
    client="check_"+module+".lsrk"
    data={"files": {str(p):hashlib.sha256(p.read_bytes()).hexdigest()
                    for p in sorted(Path("shared").glob("*.lsrk"))}}
    if module=="search_calls":
        cache=Path("search/cache.lsrk").read_text()
        text="\n".join([cache,(build/"search_calls.lsrk").read_text(),(build/client).read_text()])
        (build/client).write_text(text)
        data["joined_sha256"]=hashlib.sha256(text.encode()).hexdigest()
    if module=="pack_store":
        # Pack and row internals belong to the existing single-source join.
        # Do not define a second representation in the public module graph.
        from join import library
        production=library(groups=["rotation","rows","packs"])
        scalar=Path("rows/oracle/replay.lsrk").read_text().split("fn p3_rt_eq(")[0]
        text="\n".join([production,(build/"batch_groups.lsrk").read_text().replace("pub fn ","fn "),
                       (build/"pack_store.lsrk").read_text(),scalar,(build/client).read_text()])
        (build/client).write_text(text)
        data["joined_sha256"]=hashlib.sha256(text.encode()).hexdigest()
    if not audit:
        tests=complete(json.loads(run(laser,"test",client,"--native-timeout-ms","3600000","--json")),client)
        assert tests["ok"] and tests["passed"] and not tests["failed"]
        data.update(tests=tests["passed"],arms=tests["arms"])
        for target in ("native64","wasm32"):
            proof=json.loads(run(laser,"verify",client,"--lean","--target="+target,"--json"))
            assert proof["ok"] and proof["lean_certify_ok"]
            approved=proof["lean_approved_sites"]
            data[target]=dict(approved=approved,residual=proof["lean_total_sites"]-approved)
    run(laser,"build",client,"--target=wasm32","--dev" if audit else "--release","--lean","-o","suite.wasm")
    run("node",root/"oracle/wasm.mjs")
    guards={"fields":["fields_pair","fields_exposed","fields_name"],"search_calls":["cache_read","cache_write","cache_change"],"known":["known_slot"],"publication":["impact_start"],"solver_tables":["motion_append","motion_pose","motion_velocity"],"visitors":["visit_triangle","visit_core","visit_corner","visit_part"],"feature_keys":["key_start"],"workspace":["step_set","step_return","frontier"],"events":["event_impact","event_clamp","event_first","event_offer"],"pack_store":["pack_width","shadow_width"],"batch_groups":["batch_op","batch_count","batch_lane"],"kernel":["kernel_create","kernel_enter","kernel_leave"],"discovery":["discovery_start","discovery_local"],"flights":["plane","flight_count","flight_slot","flight_i","flight_j"],"worklists":["work_snapshot","neighbor"],"feedback":["roll_spent","send_keep","send_words"],"links":["child_next","joint_slot","joint_store"],"overlaps":["overlap_find","overlap_emit","overlap_mark"],"mesh_view":["bind","root","incident"],"ledger":["map_row","map_insert","map_slot","map_impulse","map_before","map_after","observed"],"regions":["region_index","region_state"],"narrow":["narrow_a","narrow_b"],"solver_rows":["entry","entry_append","entry_find","entry_tag","entry_slot"],"changed_paths":["path_window","path_start","path_slot"],"adjacent":["owner","order"],"tree_hits":["hit_id","hit_pair"],"shape_spans":["shape_kind","shape_length","shape_append","shape_count"],"tree_nodes":["node_extent","node_store","node_parent","node_load"],"sweeps":["sweep_create","sweep_append","sweep_slot","sweep_support"],"slots":["slot_create","slot_store","slot_reject","slot_next"],"solver_bodies":["motion","start","rewrite","row","dynamic"],"body":["columns","mode","slot"],"geometry":["kind","store","move"],"patch":["append","point","point_count","count","degraded","lower","keys","pick"],"part":["part","index","part_store","select"],"proxy":["presence","insert","bound"],"scratch":["budget","storage","extent","growth","size"]}
    if module in guards:
        run("node",root/"oracle/guards.mjs",module)
        data["refused_preconditions"]=guards[module]
    if module=="scratch" and not audit:
        # Each arena is limited independently in test_scratch_refusal.
        # Require the release control to pass before editing its build copy.
        path=build/"scratch.lsrk"
        original=path.read_text()
        data["refused_allocations"]=[]
        try:
            for field,width in (("poly",3),("buffer",3),("hits",8)):
                before=f"if not {field}.fill(next*{width},0): return false"
                assert original.count(before)==1
                path.write_text(original.replace(before,before.replace("false","true")))
                run(laser,"build",client,"--target=wasm32","--dev","--lean","-o","suite.wasm")
                run("node",root/"oracle/wasm.mjs",reject=True)
                data["refused_allocations"].append(field)
        finally:
            path.write_text(original)
    return data


if __name__=="__main__":
    if sys.argv[1:]:
        assert sys.argv[1]=="audit" and len(sys.argv)==3
        verify(sys.argv[2],True)
    else:
        evidence["modules"]={}
        for source in sorted(Path("shared").glob("check_*.lsrk")):
            name=source.stem.removeprefix("check_")
            data=verify(name)
            print(name,data["tests"],data["arms"],data["native64"],data["wasm32"],flush=True)
            evidence["modules"][name]=data
        assert evidence["modules"]
        Path("shared/evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
