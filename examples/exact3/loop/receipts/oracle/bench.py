import json, shutil, subprocess, sys, os
from check import tree, work, root, run, stage, build

stage()
build()
messages = run(["cargo","build","--offline","--locked","--release","--message-format=json","-p","sha2@0.10.9"], tree)
paths = [p for line in messages.splitlines() if line.startswith("{") for p in json.loads(line).get("filenames",[])
         if "/libsha2" in p and p.endswith(".rlib")]
assert paths
# Compile exactly the two original functions, including formatting and allocation.
with (work/"reference.rs").open("w") as f:
    for file, fn in [("receipt","component"),("tree","digest")]:
        s = (tree/f"loop/src/{file}.rs").read_text()
        start = s.index("pub(crate) fn "+fn)
        f.write(s[start:s.index("\n}",start)+2]+"\n")
shutil.copy("oracle/bench.rs",work)
from pathlib import Path
run(["rustc","-O","-Cpanic=abort","--edition=2021","bench.rs","-L",".","-lstatic=receipts","--extern","sha2="+paths[0],
     *sorted({"-Ldependency="+str(Path(p).parent) for line in messages.splitlines() if line.startswith("{") for p in json.loads(line).get("filenames",[]) if p.endswith(".rlib")})], work)
print("pair,arm,ns,peak_rss_bytes")
for i in range(7):
    for arm in (["rust","k"] if i%2==0 else ["k","rust"]):
        p = subprocess.Popen(["./bench",arm],cwd=work,stdout=subprocess.PIPE)
        _,status,usage=os.wait4(p.pid,0)
        assert status==0
        p.returncode=0
        print(i,arm,int(p.stdout.read()),usage.ru_maxrss*(1 if sys.platform=="darwin" else 1024),sep=",")
