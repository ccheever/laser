from pathlib import Path
import shutil
dependencies=["storage/shared"]
required=["core_protocol_reserve","core_protocol_next","core_protocol_forget"]
native_cases=["outcomes"]
focus_keys={"reserve":["clocks","outcomes"]}
def prepare(rust, group, generated, run):
    shutil.copytree(rust/"engine/core/src","probe")
    for key in ["journal"]:
        shutil.copyfile(group/"oracle"/(key+".rs"), "probe/"+key+"_protocol.rs")
        with Path("probe/"+key+".rs").open("a") as f:
            f.write('\ninclude!("'+key+'_protocol.rs");\n')
    with Path("probe/lib.rs").open("a") as f:
        f.write("\nextern crate std; fn main(){journal::collect();}\n")
    run("env","OUT_DIR="+str(generated),"rustc","--edition","2021","-Cpanic=abort","probe/lib.rs","-o","probe-protocol")
    run("./probe-protocol")
