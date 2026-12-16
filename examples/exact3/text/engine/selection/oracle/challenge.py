"""Build a selector per entry over a stock crate with added private oracles."""
from pathlib import Path
import json,os,platform,re,sys
folder=Path(__file__).resolve().parent
sys.path.insert(0,str(folder.parents[1]/"oracle"))
from run import run,scratch
from workspace import prepare
import returns

def check():
    names=sorted(set((folder/"native.txt").read_text().split())|{"lu_fits","te_hidden_piece","te_selection_switch_queue"})
    root=prepare("challenge")
    src=root/"text/engine/src"
    probe=(folder/"challenge.rs").read_text()
    assert sorted(re.findall(r"check!\((\w+),",probe))==names
    with (src/"lines/hyphen.rs").open("a") as f:
        f.write("\nconst NAMES:&[&str]=&"+str(names).replace("'",'"')+";\n"+probe)
    with (src/"lines.rs").open("a") as f: f.write("\npub use hyphen::challenge;\n")
    with (src/"lib.rs").open("a") as f: f.write("\npub use lines::challenge;\n")
    flags,dest=returns.build(names)
    log=run("cargo","build","--message-format=json","--locked","--offline","-p","exact-text",cwd=root,env=dict(os.environ,RUSTFLAGS=flags))
    dependencies=sorted({Path(f).parent for line in log.splitlines() if line.startswith("{")
        for f in json.loads(line).get("filenames",[]) if f.endswith(".rlib")})
    build=Path(os.environ["CARGO_TARGET_DIR"])/"debug"
    bridge=scratch/"challenge.rs"
    bridge.write_text("""
#[no_mangle]
pub extern "C" fn test_slot(slot:u32,select:extern "C" fn(u32,u64,u64)->u64)->bool {
    exact_text::challenge(slot,select)
}
""")
    lib="libchoose."+("dylib" if platform.system()=="Darwin" else "so")
    run("rustc","--edition=2021","--crate-type=cdylib","challenge.rs",
        "--extern",f"exact_text={build}/libexact_text.rlib",*(f"-Ldependency={p}" for p in dependencies),
        "-L",f"dependency={dest}","-L","native=.","-o",lib)
    (scratch/"choose.c").write_text("""
#include <stdint.h>
#include <stdbool.h>
#include <stdlib.h>
extern bool test_slot(uint32_t,uint64_t(*)(uint32_t,uint64_t,uint64_t));
static uint64_t select_word(uint32_t id, uint64_t k, uint64_t rust) {
    return id==ENTRY ? rust : k;
}
int main(int argc,char **argv) {
    return test_slot(atoi(argv[1]),select_word) ? 0 : 86;
}
""")
    refused=[]
    for i,name in enumerate(["baseline",*names]):
        run("clang","-O2",f"-DENTRY={i}","choose.c","-L.","-lchoose","-Wl,-rpath,@loader_path" if platform.system()=="Darwin" else "-Wl,-rpath,$ORIGIN","-o","choose")
        if i==0:
            run("./choose",0)
            for j in range(1,len(names)+1):
                output=run("./choose",j)
                match=re.search(rf"word {j} (\d+) (\d+) (\d+)",output)
                assert match and match[1]==match[2] and int(match[1])^1==int(match[3])
        else:
            p=run("./choose",i,probe=True)
            m=re.search(rf"word {i} (\d+) (\d+) (\d+)",p.stdout)
            assert p.returncode==86 and m and len(set(m.groups()))==1,(name,p.stdout[-500:])
            refused.append(name)
    print("Rust substitutions refused",len(refused),flush=True)
    return refused
if __name__=="__main__": check()
