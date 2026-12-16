from pathlib import Path
import shutil
dependencies=["storage/shared"]
required=["core_protocol_reserve","core_protocol_next","core_protocol_forget"]
native_cases=["outcomes","traffic","admission"]
focus_keys={}
def prepare(rust, group, generated, run):
    shutil.copytree(rust/"engine/core/src","probe")
    for key in ["journal","door"]:
        shutil.copyfile(group/"oracle"/(key+".rs"), "probe/"+key+"_protocol.rs")
        with Path("probe/"+key+".rs").open("a") as f:
            f.write('\ninclude!("'+key+'_protocol.rs");\n')
    with Path("probe/lib.rs").open("a") as f:
        f.write("\nextern crate std; fn main(){journal::collect();door::collect();}\n")
    run("env","OUT_DIR="+str(generated),"rustc","--edition","2021","-Cpanic=abort","probe/lib.rs","-o","probe-protocol")
    run("./probe-protocol")
    schedules(rust,group,run)
required+=["core_door_identity","core_door_reply","core_door_same_scope","core_door_scope","core_door_advance"]
required_calls=[("exact-core-plan","core_protocol_reserve")]
focus_keys.update({"reserve":["clocks","outcomes"],"identity":["admission","traffic"],"tickets":["admission","traffic"]})
native_cases+=["maximum","abort","scratch","inverses"]
focus_keys.update({"scratch":["scratch","steps"],"journal":["inverses","steps"],"rollback":["abort"]})
required+=["core_journal_work","core_scratch_trim"]
# The journal's log (../../shared/journal.lsrk) and the rest of journal.rs.
required+=["core_journal_begin","core_journal_scope","core_journal_first_touch","core_journal_note",
           "core_journal_undo","core_journal_touched","core_scratch_left","core_scratch_splice",
           "core_paged_len","core_paged_grows","core_paged_shrinks","core_paged_keep","core_paged_last",
           "core_protocol_finish"]
focus_keys["journal"]+=["log","paged","pages"]
focus_keys["scratch"]+=["resets","pages"]
focus_keys["reserve"]+=["pages"]

def schedules(base,group,run):
    import json
    messages=run("cargo","test","--offline","--locked","-p","exact-core","--test","door_schedules","--no-run","--message-format=json",cwd=base)
    args=[]
    for msg in messages.splitlines():
        m=json.loads(msg)
        if m["reason"]!="compiler-artifact":continue
        name=m["target"]["name"]
        if m["filenames"] and any(f.endswith((".rlib",".so",".dylib")) for f in m["filenames"]):
            args+=["-Ldependency="+str(Path(m["filenames"][0]).parent)]
        if name in {"exact_core","exact_core_layout","exact_model"}:
            rlib=Path(next(f for f in m["filenames"] if f.endswith(".rlib")))
            args+=["--extern",name+"="+str(rlib)]
    for f in ["door_schedules/subject.rs","support/interim_plan.rs"]:
        p=Path("tests")/f
        p.parent.mkdir(parents=True,exist_ok=True)
        shutil.copyfile(base/"engine/core/tests"/f,p)
    shutil.copyfile(group/"oracle/schedules.rs","schedules.rs")
    run("rustc","--edition","2021","-Awarnings",*args,"schedules.rs")
    run("./schedules")
native_cases+=["reads","schedules"]
