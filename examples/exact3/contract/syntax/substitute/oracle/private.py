"""Exercise crate-private interfaces outside both test suites."""
from pathlib import Path as P
import json, os, shutil, subprocess, sys
here = P(__file__).resolve().parent
root = P(os.environ["RUST_TREE"])
libs = [P(f) for l in open("artifacts.json") for f in json.loads(l).get("filenames",[])]
motion, = [f for f in libs if f.name.startswith("libexact_motion") and f.suffix==".rlib"]
stage = P("private")
src = stage/"work/contract/syntax/src"
shutil.copytree(root/"contract/syntax/src",src,dirs_exist_ok=True)
shutil.copy("actions.txt",src)
for mode in ("original","adapted"):
    if mode=="adapted":
        subprocess.run([sys.executable,"-B",here/"adapter/install.py"],cwd=stage,check=True)
    with open(src/"lib.rs","a") as f:
        f.write("\nfn main(){ inline::probe() }\n")
    (src/"inline.rs").write_bytes((root/"contract/syntax/src/inline.rs").read_bytes()+b"\n"+(here/"private.rs").read_bytes())
    binary=stage/mode
    subprocess.run(["rustc","--edition","2024","-C","panic=abort","--crate-name","probe",
        "--extern",f"exact_motion={motion}","--extern","su=libsu.rlib","-L",".",
        *[x for p in sorted({f.parent for f in libs}) for x in ["-L","dependency="+str(p)]],
        src/"lib.rs","-o",binary],check=True)
    (stage/(mode+".txt")).write_bytes(subprocess.check_output([binary]))
a,b=[(stage/(m+".txt")).read_bytes().splitlines() for m in ("original","adapted")]
assert len(a)==len(b)==7
for i,(one,two) in enumerate(zip(a,b)):
    assert one==two,(i,one,two)
for op,i in ((14,0),(4,5),(5,6)):
    bad=subprocess.check_output([stage/"adapted"],env=dict(os.environ,SU_SKIP=str(op)))
    assert bad.splitlines()[i]!=a[i],op
P("private.json").write_text(json.dumps(dict(cases=len(a),skips_refused=[14,4,5])))
print("Matched seven private cases and rejected three bypasses")
