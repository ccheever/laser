"""Use only libraries reported by this invocation of Cargo."""
import json
from pathlib import Path
import sys

dirs=set()
libs={}
for line in sys.stdin:
    msg=json.loads(line)
    if msg["reason"]!="compiler-artifact":
        continue
    for name in msg["filenames"]:
        path=Path(name)
        if path.suffix not in {".so",".dylib",".rlib"}:
            continue
        dirs.add(path.parent)
        key=msg["target"]["name"]
        if path.suffix==".rlib" and key in {"serde_json","exact_scene","exact_scene_images"}:
            libs[key]=path
for directory in sorted(dirs):
    print("path",directory,sep="\t")
for key,path in libs.items():
    print(key,path,sep="\t")
