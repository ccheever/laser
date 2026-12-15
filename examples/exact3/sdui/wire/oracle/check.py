"""Rebuild the oracle and joined module. Never infer a rung from coverage.csv."""
import json, os, platform, re, subprocess, sys
from pathlib import Path
from shlex import join
root = Path.cwd()
s = Path(os.environ["TMPDIR"])
def pin(key, default):
    if key in os.environ: return os.environ[key]
    if "KPORT" in os.environ:
        return (Path(os.environ["KPORT"])/(key.lower().replace("_","-"))).read_text().strip()
    return default
laser = os.environ["LASER"]
bench = sys.argv[1:] == ["bench"]
report = root / ("bench.json" if bench else "evidence.json")
evidence = dict(compiler=pin("COMPILER_PIN","378c10b84def2dd2baa2c8a5c6f9fd7d15c7f5fe"),
                exact3=pin("EXACT3_PIN","fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f"),
                host=platform.platform(),rungs={},passed=False)
def save():
    report.write_text(json.dumps(evidence,indent=2)+"\n")
def run(stage,*cmd,cwd=s):
    def portable(value):
        for path, key in [(laser,"$LASER"),(s,"$WORK"),(root,"$CRATE")]:
            value=value.replace(str(path),key)
        return value
    rec=dict(command=portable(join(map(str,cmd))),cwd=portable(str(cwd)))
    evidence["rungs"].setdefault(stage,[]).append(rec)
    print(rec["command"],flush=True)
    save()
    p=subprocess.run(cmd,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    rec["exit"]=p.returncode
    log=s/f"{stage}-{len(evidence['rungs'][stage])}.log"
    log.write_text(p.stdout)
    if p.returncode:
        rec["error"]=p.stdout[-2500:]
        save()
        sys.exit(rec["error"])
    if stage!="bench":print(p.stdout[:300])
    save()
    return rec,p.stdout

save()
run(2,"bash","oracle/record.sh",cwd=root)
rec,_=run(2,"python3","oracle/vectors.py",cwd=root)
rec.update(json.loads((s/"counts.json").read_text()))
files=(root/"order").read_text().split()
extra=["oracle/replay.lsrk","oracle/private.lsrk","oracle/committed.lsrk"]
code="\n".join(Path(x).read_text() for x in files)
tests="\n".join(Path(x).read_text() for x in extra)
(s/"wire.lsrk").write_text(code+"\n"+tests)
(s/"production.lsrk").write_text(code)
if not bench:
    rec,out=run(2,laser,"test","wire.lsrk")
    passed,total=map(int,re.search(r"(\d+)/(\d+) passed",out).groups())
    assert passed==total
    rec.update(passed=passed,total=total,arms=["optimized","forced checks ASan/UBSan","Pilot"])
    rec,out=run(2,"python3","oracle/mutate.py",cwd=root)
    rec["refused"]=out.splitlines()
    assert len(rec["refused"])==20
    rec,out=run(2,"python3","oracle/audit.py",cwd=root)
    rec["audit_refusals"]=out.splitlines()
    assert len(rec["audit_refusals"])==28
    rec,out=run(1,laser,"verify","production.lsrk","--lean","--target=native64")
    assert "PROVED" in out
    rec["verified"]=out.splitlines()[0]
rec,out=run(1,laser,"build","production.lsrk","--release","--lean","--target=native64","--emit-abi","abi","--static-lib","abi/libwire.a")
approved,sites=map(int,re.search(r"(\d+)/(\d+) CheckIr",out).groups())
rec.update(approved=approved,residual=sites-approved)
cargo=["--offline","--locked","--release"]
if bench:
    rec,out=run("bench","cargo","run",*cargo,"--bin","compare","--","bench",cwd=s/"ref")
    rec["workload"]="skeleton_id, 4096 calls on 4096 seeded bytes"
    rec["samples"]=[line for line in out.splitlines() if line.startswith("paired ")]
    assert len(rec["samples"])==3
    rec["shared_peak_rss"]=[x for x in out.splitlines() if x.startswith("paired_process ")]
    print(*rec["samples"],*rec["shared_peak_rss"],sep="\n")
else:
    rec,out=run(2,"cargo","test",*cargo,"--test","sdui_wire",cwd=s/"ref")
    rec["original_tests"]=int(re.search(r"ok. (\d+) passed",out)[1])
    rec,out=run(2,"cargo","run",*cargo,"--bin","compare",cwd=s/"ref")
    rec["additional_native"]=[x for x in out.splitlines() if x[:1].isdigit()]
    names=["laser_"+x for x in re.findall(r"^pub fn (test_sw_\w+)\(",tests,re.M)]
    rec,out=run("wasm",laser,"build","wire.lsrk","--release","--lean","--target=wasm32","--wasm-ld-arg","-z","--wasm-ld-arg","stack-size=8388608",*[a for x in names for a in ("--wasm-export",x)])
    rec["sites"]=re.search(r"LEAN (\d+/\d+)",out)[1]
    rec,out=run("wasm","node",root/"oracle/wasm.mjs",*names)
    rec["passed"]=out.count("wasm passed")
    assert len(names)==rec["passed"]>0
    run(3,"python3","oracle/adapter/setup.py",cwd=root)
    for package,minimum in [("exact-sdui-wire",6),("exact-sdui-host",17)]:
        rec,out=run(3,"cargo","test",*cargo,"-p",package,cwd=s/"integration")
        rec["passed"]=sum(map(int,re.findall(r"test result: ok. (\d+) passed",out)))
        rec["cases"]=re.findall(r"^test (\S+) \.\.\. ok$",out,re.M)
        assert rec["passed"]==len(rec["cases"])>=minimum
evidence["passed"]=True
save()
