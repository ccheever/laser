"""Check arena-backed rows with the generated native owner, including drop."""
import csv
import hashlib
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

group=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(group.parent/"oracle"))
from run import compiler_pin,scratch
from groups import fragment

def sweep():
    dest=group/"oracle/sweeps"
    base=scratch/"owner_sweep"
    base.mkdir(exist_ok=True)
    paths=["shared/breaks.lsrk","shared/bands.lsrk","shared/balance_poll.lsrk","selection/balance.lsrk",
           "vendor/layout/unit/types.lsrk","vendor/layout/unit/lib.lsrk"]
    source="\n".join(fragment(group.parent/p) for p in paths)
    support=re.sub(r"^@export_abi\n", "", source,flags=re.M).replace("pub fn ","fn ")
    (base/"support.txt").write_text(support+"\n")
    (base/"store.lsrk").write_text(fragment(group/"store.lsrk"))
    for file in [group/"owner.lsrk",scratch/"choices.bin",group/"oracle/store.sh",group/"oracle/store.rs"]:
        shutil.copyfile(file,base/file.name)
    answer=subprocess.check_output(["bash","store.sh"],cwd=base,text=True)
    count=int(answer.strip())
    assert count>0
    helper=group.parent/"oracle/fast_replay.py"
    fast='cat support.txt store.lsrk owner.lsrk > native.lsrk && python3 quick.py'
    prepared=False
    result={}
    for name in ["owner","store"]:
        ledger=dest/(name+".tsv")
        receipt=dest/(name+".sha256")
        digest=hashlib.sha256(compiler_pin().encode())
        for f in ["support.txt","store.lsrk","owner.lsrk","choices.bin","store.sh","store.rs"]:
            digest.update(hashlib.sha256((base/f).read_bytes()).digest())
        digest.update(Path(__file__).read_bytes())
        digest.update(helper.read_bytes())
        def key():
            return digest.hexdigest()+" "+hashlib.sha256(ledger.read_bytes()).hexdigest()+"\n"
        if not (ledger.exists() and receipt.exists() and receipt.read_text()==key()):
            if not prepared:
                # Compile the fixed Rust observer once. Only the K library
                # changes between runs of the native development backend.
                assert (base/"api/native.rs").exists()
                (base/"records").mkdir(exist_ok=True)
                (base/"quick.py").write_text("""from fast_replay import Path,run,sys
import resource
resource.setrlimit(resource.RLIMIT_CPU,(6,6))
sys.exit(run(Path("native.lsrk"),"TeSelectionOwner"))
""")
                shutil.copyfile(helper,base/"fast_replay.py")
                (base/"observer.rs").write_text((base/"store.rs").read_text()+
                    '\n#[no_mangle] pub extern "C" fn te_compare(){ main() }\n')
                subprocess.run(["rustc","--edition=2021","--crate-type=rlib","--crate-name","te_selection",
                    "api/native.rs","-o","libobserver_api.rlib"],check=True,cwd=base)
                subprocess.run(["rustc","--edition=2021","--crate-type=staticlib","-C","panic=abort",
                    "--extern","te_selection=libobserver_api.rlib","observer.rs","-o","observer.a"],check=True,cwd=base)
                prepared=True
            out=scratch/(name+".tsv")
            run=subprocess.run(["kmutate",name+".lsrk","--root",".","--jobs","2","--max","40",
                "--seed","1","--fast",fast,"--run","bash store.sh","--out",str(out)],cwd=base,env=dict(os.environ,TE_BASE=str(base)))
            assert run.returncode in (0,1)
            ledger.write_text(out.read_text().replace(str(base)+"/",""))
            receipt.write_text(key())
        rows=list(csv.DictReader(ledger.open(),delimiter="\t"))
        assert rows and all(r["result"] in ("refused","SURVIVED") for r in rows)
        result[name]=dict(sha256=digest.hexdigest(),faults=len(rows),
                          survived=sum(r["result"]=="SURVIVED" for r in rows))
    return count,result

if __name__=="__main__": print(sweep())
