from pathlib import Path
import shutil
dependencies=["storage/shared"]
required=["core_protocol_reserve","core_protocol_next","core_protocol_forget"]
native_cases=["outcomes","traffic","admission"]
focus_keys={"reserve":["clocks","outcomes","traffic","admission"]}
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
required+=["core_door_identity","core_door_reply","core_door_same_scope","core_door_scope","core_door_advance"]
required_calls=[("exact-core-plan","core_protocol_reserve")]
focus_keys.update({"reserve":["clocks","outcomes"],"identity":["admission","traffic"],"tickets":["admission","traffic"]})
native_cases+=["maximum","abort","scratch","inverses"]
focus_keys.update({"scratch":["scratch","steps"],"journal":["inverses","steps"],"rollback":["abort"]})
required+=["core_journal_work","core_journal_first","core_scratch_trim"]
