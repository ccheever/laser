dependencies=["vendor/base/text","fonts/schema"]
native_cases=[]
focus_keys={"kind":["kinds"]}
required=["core_kind_wire","core_kind_child","core_kind_text","core_kind_leaf"]
def prepare(rust,group,generated,run):
    import shutil
    shutil.copyfile(rust/"engine/core/tests/support/interim_plan.rs","interim_plan.rs")
