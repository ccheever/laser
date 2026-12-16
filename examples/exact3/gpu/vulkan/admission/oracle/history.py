"""Identify direct vector and guard inputs independently for each K file."""
import json, os, re, hashlib
from pathlib import Path

def sha(data):
    return hashlib.sha256(data).hexdigest()

def corpus(name):
    entries=set(re.findall(r"^pub fn (gv_\w+)\(",Path(name).read_text(),re.M))
    if name in ("draw.lsrk","pipelines.lsrk"):
        entries.add("gv_preflight_begin")
    if name=="pipelines.lsrk": entries.add("gv_admission_select")
    lines=Path("oracle/expanded").read_bytes().splitlines(True)
    if "gv_admission_select" in entries: lines+=Path("oracle/refusals").read_bytes().splitlines(True)
    return b"".join(line for line in lines if json.loads(line)[0] in entries)

def current(name):
    source=Path(name).read_bytes()
    modules=re.findall(r'^from "([^"]+)" import',source.decode(),re.M)
    providers=[next(Path("../vendor/base").glob("*/radix.lsrk")),Path("../vendor/device/types.lsrk"),
               Path("../vendor/manifest/hash.lsrk"),Path("../core/convert.lsrk")]
    groups={"maps":["owner"],"select":["select","dispatch"],"pipelines":["select"],
            "admission":["guards"],"draw":["more","draw"],"preflight":["more","draw"]}
    stem=Path(name).stem
    names=groups.get(stem,[stem if name in Path("owner.txt").read_text().splitlines() else "more"])
    guards=b"".join(Path("oracle/"+("guards" if n=="guards" else n+"_guards")+".lsrk").read_bytes() for n in names)
    if name=="snapshot.lsrk":
        guards=next(x for x in guards.split(b"pub fn ") if x.startswith(b"test_gv_admission_short_snapshot("))
    return dict(compiler=os.environ["K_PIN"],source=sha(source),guards=sha(guards),
                vectors=sha(corpus(name)),providers={p.name:sha(p.read_bytes()) for p in providers},
                shared={p:sha(((Path("..") if p=="shared.lsrk" else Path("../shared"))/p).read_bytes()) for p in modules},
                tools={n:sha(Path("oracle/"+n).read_bytes()) for n in ["history.py","sweep.py","driver.c","program.py"]})

def previous(name):
    path=Path("evidence.json")
    if not path.exists():return None
    old=json.loads(path.read_text()).get("mutations",{}).get(name)
    if old and old.get("verified",old.get("inputs"))==current(name):
        if "verified" in old:
            # Only unchanged pre-audit results have a migration baseline.
            assert name in ("snapshot.lsrk","property.lsrk","stream.lsrk","image.lsrk")
            for key in ["compiler","vectors","source","providers","shared"]:
                assert old["inputs"][key]==old["verified"][key]
        else:
            assert old["total"]==len(old["faults"])
            assert old["refused"]==sum(f[-1]=="refused" for f in old["faults"])
        return old
    return None
