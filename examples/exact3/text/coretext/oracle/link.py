import json, subprocess, sys
from pathlib import Path
libs = {}
for row in open('links'):
    d=json.loads(row)
    if d.get("reason")!="compiler-artifact": continue
    for path in d["filenames"]:
        if path.endswith(".rlib"): libs[d["target"]["name"]]=path
args=["rustc","--edition=2021","-O","-Clto=thin","-Cpanic=abort",sys.argv[1],"-o",sys.argv[2],"--extern","laser_ct=liblaser_ct.rlib"]
for name, path in libs.items():
    args += ["-L", "dependency="+str(Path(path).parent),"--extern",name+"="+path]
subprocess.run(args,check=True)
