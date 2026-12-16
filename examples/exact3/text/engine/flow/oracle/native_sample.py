"""Match the generated owner ABI before linking the fixed vector driver."""
import csv
from hashlib import sha256
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import sys
import sample
from receipts import flow, scratch, samples, units, digest

ledger = samples/"native.json"
owners = ("owner","item_owner")


def symbols(path):
    text = path.read_text().split('#[path="../store')[0]
    prefix, = set(re.findall(r'laser_host__ko\d+_\w+?_[a-f0-9]{16}_',text))
    return prefix.encode(), text.replace(prefix,"OWNER_").strip()


def link(root, unit, source, fixed):
    """Keep the mutant's implementation. Only match the module identifier."""
    name = "TeItemsOwner" if unit=="store" else "TeFlowOwner"
    (root/(unit+".lsrk")).write_text(source)
    def build(*args):
        subprocess.run(args,cwd=root,check=True,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
    build(os.environ["LASER"],"build",unit+".lsrk","--owner",name,"--lean","--release",
          "--emit-abi",unit,"--static-lib","libmutant.a")
    expected, abi = symbols(scratch/unit/(unit+".rs"))
    actual, generated = symbols(root/unit/(unit+".rs"))
    if generated!=abi or len(actual)!=len(expected):
        raise ValueError("owner ABI changed")
    archive = root/"libmutant.a"
    body = archive.read_bytes()
    assert actual in body
    if actual!=expected:
        archive.write_bytes(body.replace(actual,expected))
        build("llvm-ar","s",str(archive))
    libs = ["-liconv","-framework","Security","-framework","CoreFoundation"] if platform.system()=="Darwin" else ["-ldl","-lpthread","-lm"]
    build("clang",fixed/"fixed.c",fixed/"libfixed.a",archive,*libs,"-o","fast")
    return subprocess.run([root/"fast"],cwd=scratch,capture_output=True,text=True,timeout=25)


def fast(name):
    unit=units[name]
    before=(Path(os.environ["FLOW_REFERENCE"])/(name+".lsrk")).read_text()
    after=(flow/(name+".lsrk")).read_text()
    joined=(scratch/(unit+".lsrk")).read_text()
    assert joined.count(before)==1
    try:
        proc=link(flow,unit,joined.replace(before,after),scratch)
    except (ValueError,subprocess.CalledProcessError,subprocess.TimeoutExpired):
        # On any build, link or timeout uncertainty, request the full replay.
        return
    if proc.returncode and "panicked at" in proc.stderr:
        key=sha256(after.encode()).hexdigest()
        (scratch/("native-"+name)/key).write_text(proc.stderr[:500])
        raise SystemExit(1)


def run(name):
    import check as q
    pin=q.compiler_pin()
    assert "git="+pin in q.run(q.laser,"--version")
    path=samples/"inputs.json"
    inputs=json.loads(path.read_text())
    assert inputs["environment"]==sample.common(pin)
    book=json.loads(ledger.read_text()) if ledger.exists() else {}
    old=inputs["samples"][name]
    if book.get(name,{}).get("script")==digest(Path(__file__)) and old==sample.sample(name,True):
        print("Unchanged",name)
        return
    sample.driver(name)
    marks=scratch/("native-"+name)
    marks.mkdir(exist_ok=True)
    for f in marks.iterdir():
        f.unlink()
    command='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 oracle/'
    report=samples/("sweep-"+name+".tsv")
    proc=subprocess.run(["kmutate",name+".lsrk","--root",".","--seed","1","--jobs","2",
                         "--max","40","--fast",command+"native_sample.py "+name,
                         "--run",command+"sweep.py "+name,"--out",scratch/report.name],
                        cwd=flow,env=dict(os.environ,FLOW_REFERENCE=str(flow)))
    if proc.returncode not in (0,1):
        proc.check_returncode()
    with (scratch/report.name).open() as f:
        rows=list(csv.DictReader(f,delimiter="\t"))
    assert len(rows)==40 and all(r["result"] in ("refused","SURVIVED") for r in rows)
    assert pin==q.compiler_pin()
    report.write_bytes((scratch/report.name).read_bytes())
    inputs["samples"][name]=sample.sample(name,True)
    path.write_text(json.dumps(inputs,indent=2)+"\n")
    book[name]=dict(script=digest(Path(__file__)),report=digest(report),
                    assertions=sorted(f.name for f in marks.iterdir()))
    ledger.write_text(json.dumps(book,indent=2)+"\n")
    print(name,len(book[name]["assertions"]),"distinct assertion failures",flush=True)
    if proc.returncode:
        raise SystemExit("Review "+name+" survivors")


if __name__=="__main__":
    if os.getenv("KMUTATE_ROOT"):
        fast(sys.argv[1])
    elif sys.argv[1:]==["verify"]:
        book=json.loads(ledger.read_text())
        for name in owners:
            assert book[name]["script"]==digest(Path(__file__))
            assert book[name]["report"]==digest(samples/("sweep-"+name+".tsv"))
    else:
        for name in sys.argv[1:] or units:
            if name in owners:
                run(name)
            else:
                subprocess.run([sys.executable,flow/"oracle/sample.py",name],check=True)
