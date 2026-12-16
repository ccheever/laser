from join import sources
dependencies=["vendor/base/"+f for f in ("text","fields","radix","ascii","number")]+sources("fonts")+["storage/wire","style/admission","style/wire"]
native_cases=[]
focus_keys={"kind":["kinds"]}
required=["core_kind_wire","core_kind_child","core_kind_text","core_kind_leaf"]
def prepare(rust,group,generated,run):
    import shutil
    shutil.copyfile(rust/"engine/core/tests/support/interim_plan.rs","interim_plan.rs")
    src=(rust/"engine/core/tests/slot_identity.rs").read_text()
    from pathlib import Path
    a=src.index("fn program(ops:")
    Path("program.rs").write_text(src[a:src.index("\n#[test]",a)])
native_cases+=["sections","layouts"]
focus_keys.update({"dispatch":["traps","limits","direct"],"loader":["sections","interim","loader_edges"],"layout":["layouts","descriptor","sections","schema_limit"]})
required+=["core_vm_divide","core_vm_load","core_vm_continue"]
required_calls=[("exact-core-plan","core_vm_mount_limit"),("exact-core-plan","core_kind_child")]

def generated(lib,run):
    import json
    run("clang","-std=c11","-O3","-ffp-contract=off","-c","native/unit.c","-o","geometry.o")
    run("rustc","--edition","2021","-O","-Awarnings","-Cpanic=abort","--extern","exact_core="+lib,
        "-Clink-arg=geometry.o","generated.rs")
    counts=json.loads(run("./generated"))
    assert counts["inputs_per_table"]>=1000000
    assert counts["streams"]>=1000000
    return counts
focus_keys.update({"env":["environment","segment_edges","regions"],"driver":["owner","environment","owner_edges"]})
dependents=["exact-core-layout"]
focus_keys["points"]=["collapsed","receipt","lines","line_overflow","text_workspace","max_grid"]
focus_keys["eligibility"]=["tree","gaps","paint","paths"]
required+=["core_solver_gaps","core_grid_limit","core_grid_finish"]
native_cases+=["compiled","zero_space","descriptor","schema_limit"]
focus_keys["compile"]=["compiled","pool","empty_plan","zero_space"]
required_calls.append(("exact-core-plan","core_vm_text"))
required+=["core_vm_record","core_vm_extend"]
focus_keys["refusal"]=["refusal"]
required+=["core_range_font_size","core_em_length"]

def example():
    import re
    from pathlib import Path
    counts=Path("example.counts").read_text()
    calls={}
    for name in ("core_vm_load","core_vm_continue"):
        match=re.search(r"^  laser_"+name+r":\n    Hash: .*\n    Counters: .*\n    Function count: (\d+)",counts,re.M)
        assert match and int(match[1])>0,name
        calls[name]=int(match[1])
    return dict(command="cargo run --offline --locked -p exact-core --example text_plan_size",exit=0,calls=calls)
focus_keys["admission"]=["admission","count_limit","count_buffers"]
required_calls.append(("exact-core-plan","core_admission_add"))
focus_keys["bindings"]=["bindings","binding_flags","binding_buffers"]
required_calls.append(("exact-core-plan","core_binding_inspect"))
focus_keys["intern"]=["intern","bucket_edges"]
required_calls.append(("exact-core-plan","core_vm_intern"))
required_calls.extend(("exact-core-plan",name) for name in (
    "core_solver_gaps","core_tree_gaps","core_caption_gaps","core_paint_gaps","core_vm_continue",
))
# BoxStyle's style is the published computed row (../shared/style.lsrk):
# K applies each declaration and derives the facts the passes read.
focus_keys["box_style"]=["box_style","box_words","box_viewport","box_apply"]
required+=["core_computed_begin","core_box_style_apply","core_box_style_close","core_box_style_facts","core_box_style_grid"]
required_calls.extend(("exact-core-plan",name) for name in (
    "core_computed_begin","core_box_style_apply","core_box_style_close","core_box_style_facts","core_box_style_viewport",
))
