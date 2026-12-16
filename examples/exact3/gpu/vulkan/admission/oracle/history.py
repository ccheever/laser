"""Record exactly which corpus, tests, imports and pin each mutation run used."""
import json, os, re, hashlib
from pathlib import Path

def sha(data):
    return hashlib.sha256(data).hexdigest()

def fingerprint(name, vectors, guards, providers):
    source=Path(name).read_bytes()
    modules=re.findall(r'^from "([^"]+)" import',source.decode(),re.M)
    return dict(compiler=os.environ["K_PIN"],source=sha(source),guards=sha(guards),
                vectors=sha(vectors),providers=providers,
                shared={p:sha(((Path("..") if p=="shared.lsrk" else Path("../shared"))/p).read_bytes()) for p in modules})

def inputs():
    providers=[next(Path("../vendor/base").glob("*/radix.lsrk")),Path("../vendor/device/types.lsrk"),
               Path("../vendor/manifest/hash.lsrk"),Path("../core/convert.lsrk")]
    return {p.name:sha(p.read_bytes()) for p in providers}

def current(name,historical=False):
    entries=set(re.findall(r"^pub fn (gv_\w+)\(",Path(name).read_text(),re.M))
    if name in ("draw.lsrk","pipelines.lsrk"):
        entries.add("gv_preflight_begin")
    def selected(line):
        entry,q,_,_=json.loads(line)
        if entry not in entries:return False
        # The earlier sweep predates the additional nonfinite, minus-zero
        # and subnormal viewport probes. Verify its exact original corpus.
        if historical and entry=="gv_preflight_begin" and q[:4]==[999,12,17,8]:
            return not any(x in (1,0x80000000,0x7f800000,0xff800000,0x7fc00000) for x in q[4:8])
        return True
    vectors=b"".join(line for line in Path("oracle/expanded").read_bytes().splitlines(True) if selected(line))
    if name in Path("owner.txt").read_text().splitlines():
        guards=Path("oracle/owner_guards.lsrk" if name=="maps.lsrk" else "oracle/"+Path(name).stem+"_guards.lsrk").read_bytes()
    else:
        guards=Path("oracle/guards.lsrk").read_bytes()+Path("oracle/more_guards.lsrk").read_bytes()
    if name=="pipelines.lsrk": guards+=Path("oracle/select_guards.lsrk").read_bytes()
    if name=="select.lsrk":
        guards+=Path("oracle/dispatch_guards.lsrk").read_bytes()
        vectors+=Path("oracle/refusals").read_bytes()
    return fingerprint(name,vectors,guards,inputs())

def previous(name):
    path=Path("evidence.json")
    if not path.exists():return None
    data=json.loads(path.read_text())
    old=data.get("mutations",{}).get(name)
    if old and old.get("inputs")==current(name,old.get("revision")=="a8e78db5cc"):
        return old
    return None
