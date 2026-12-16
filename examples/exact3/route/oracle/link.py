"""Resolve only artifacts emitted by this locked Cargo build, on both hosts."""
import itertools, json, os, subprocess, sys
from pathlib import Path

s=Path(os.environ["S"])
pilot=sys.argv[1]=="pilot"
cwd=Path.cwd() if pilot else Path(os.environ["R"])
names=["laser_pilot","laser_ir","laser_syntax","laser_verify"] if pilot else ["exact_route","serde_json"]
args=["cargo","build" if pilot else "test","--release","--offline","--locked","--message-format=json"]
if not pilot:
    args+=["--no-run"]
for name in (names if pilot else names[:1]):
    args+=["-p",name.replace("_","-")]
artifacts=subprocess.check_output(args,cwd=cwd,text=True)
dirs=set()
libs={name:[] for name in names}
for msg in map(json.loads,artifacts.splitlines()):
    if msg["reason"]!="compiler-artifact":
        continue
    name=msg["target"]["name"]
    for file in msg["filenames"]:
        dirs.add(Path(file).parent)
        if name in libs and file.endswith(".rlib"):
            libs[name].append(file)
assert all(libs.values()),libs
args=["rustc","--edition="+("2024" if pilot else "2021"),"-O","-C","lto=thin"]
for directory in sorted(dirs):
    args+=["-L","dependency="+str(directory)]
# Host build dependencies can also produce serde_json. Let rustc verify
# the serde_core identity instead of choosing by hash or time.
with (s/("pilot-link.log" if pilot else "link.log")).open("w") as log:
    for combo in itertools.product(*libs.values()):
        links=[f"--extern={name}={path}" for name,path in zip(names,combo)]
        result=subprocess.run(args+links+sys.argv[2:],cwd=cwd,stderr=log)
        if result.returncode==0:
            break
    else:
        sys.exit("rustc link failed, see "+log.name)
