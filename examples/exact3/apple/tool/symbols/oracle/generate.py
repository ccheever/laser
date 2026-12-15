from pathlib import Path
import shutil, os, subprocess
from integrate import bindings

def generated(work, tree, flags,run):
    bindings(work)
    src=tree/"apple/tool/src"
    (work/"ledger").mkdir(exist_ok=True)
    for p in ["ledger.rs","ledger/v0.rs"]:
        shutil.copyfile(src/p,work/p)
    for p in ["generated.rs","common.rs"]:
        shutil.copyfile(Path("oracle")/p,work/p)
    shutil.copyfile(src/"ledger/v0.rs",work/"v0.rs")
    shutil.copyfile("oracle/adapter/ledger.rs",work/"adapter.rs")
    os.environ["SYMBOL_WORK"]=str(work)
    run(["rustc","--edition=2021","-O","generated.rs",*flags,"-Lnative=.","-lstatic=symbols"],cwd=work)
    line=run(["./generated"],cwd=work)
    print(line,flush=True)
    counts={op:int(value) for op,value in (row.split() for row in line.splitlines())}
    required={"rust_crate","v0","group","product_path","product_link_map","of_bundle",
              "of_link_map","live_symbols","forbidden","findings","copied_engine_findings",
              "named_only","table","components","executable_bytes","check"}
    if set(counts)!=required or min(counts.values())<1000000 or len(set(counts.values()))!=1:
        raise RuntimeError("incomplete generated comparison: "+str(counts))
    return counts
