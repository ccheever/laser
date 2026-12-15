"""Build the mixed crate alongside the original against the same Cargo dependencies."""
import json, os, subprocess
from pathlib import Path
src=Path(os.environ["src"])
args=["rustc","--edition=2021","-Cpanic=abort","-O"]
for line in open("links"):
    obj=json.loads(line)
    if obj.get("reason")!="compiler-artifact": continue
    for f in obj["filenames"]:
        if f.endswith(".rlib"):
            args+=["-L","dependency="+str(Path(f).parent),"--extern",obj["target"]["name"]+"="+f]
subprocess.run(args+["--crate-name","adapted","--crate-type","rlib","-Lnative=.","-lstatic=ct",
                     "tree/text/coretext/src/lib.rs"],check=True)
subprocess.run(args+["-Clto=thin","--extern","adapted=libadapted.rlib",src/"oracle/catalogue.rs","-o","catalogue"],check=True)
os.environ["CT_TRACE"]="catalogue.tsv"
Path("catalogue.tsv").write_text("")
subprocess.run(["./catalogue"],check=True)
