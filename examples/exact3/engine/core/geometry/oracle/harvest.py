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
required+=["core_vm_mount_limit","core_vm_divide","core_vm_load","core_vm_continue"]
required_calls=[("exact-core-plan","core_kind_child")]
