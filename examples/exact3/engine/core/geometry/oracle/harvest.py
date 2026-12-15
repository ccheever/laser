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
focus_keys.update({"dispatch":["traps","limits"],"loader":["sections","interim"],"layout":["layouts"]})
required+=["core_vm_divide","core_vm_load","core_vm_continue"]
required_calls=[("exact-core-plan","core_vm_mount_limit"),("exact-core-plan","core_kind_child")]

def generated(lib,run):
    import json
    run("clang","-std=c11","-O3","-ffp-contract=off","-c","native/unit.c","-o","geometry.o")
    run("rustc","--edition","2021","-O","-Awarnings","-Cpanic=abort","--extern","exact_core="+lib,
        "-Clink-arg=geometry.o","generated.rs")
    counts=json.loads(run("./generated"))
    assert counts["inputs_per_table"]>=1000000
    return counts
focus_keys.update({"env":["environment"],"driver":["owner","environment"]})
dependents=["exact-core-layout"]
focus_keys["points"]=["collapsed","receipt","lines"]
focus_keys["eligibility"]=["tree","gaps","paint"]
required+=["core_solver_gaps","core_grid_limit","core_grid_finish"]
native_cases.append("compiled")
focus_keys["compile"]=["compiled","pool"]
required+=["core_vm_text","core_vm_record","core_vm_extend"]
