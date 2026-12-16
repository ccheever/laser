import sys
targets=sys.argv[1:]
if __name__=="__main__": sys.argv=sys.argv[:1]
import extended as e
import fault_run as f
from pathlib import Path
import json, os, csv, subprocess

def campaign(key,name,files,cmds):
    work=f.stage(key,files)
    args=['kmutate',name,'--root','.','--jobs','2','--max','40','--seed','1','--timeout','600','--fast',cmds[0],'--run',cmds[1],'--out','../mutants.tsv']
    table=work.parent/'mutants.tsv'
    table.unlink(missing_ok=True)
    result=subprocess.run(args,cwd=work,text=True,capture_output=True)
    log=result.stdout+result.stderr
    (work.parent/'sweep.log').write_text(log)
    assert result.returncode in (0,1) and table.exists(), log[-1000:]
    rows=list(csv.DictReader(table.open(),delimiter='\t'))
    assert 0<len(rows)<=40 and all(r['file']==name and r['result'] in ('refused','SURVIVED') for r in rows)
    bad=[r for r in rows if r['result']=='SURVIVED']
    assert result.returncode==int(bool(bad))
    pin=os.environ['K_PIN']
    data=dict(compiler=pin,files=f.inputs(files),command=args,inputs_sha256=f.record(pin,files,cmds),seeded=len(rows),refused=len(rows)-len(bad))
    f.add_counts(data,log)
    return data,bad


def sweep(stem):
    name=stem+".lsrk"
    tests=Path("oracle",stem+"-tests.lsrk").read_bytes()
    header=b""
    files={name:Path(name).read_bytes(),"wasm.cjs":Path("../oracle/wasm.cjs").read_bytes()}
    for line in files[name].splitlines(True):
        if line.startswith(b'from "'):
            module=line.split(b'"')[1].decode()
            files[module]=e.deps[module]
    if stem=="sink":
        header=Path("clock.lsrk").read_bytes()
        guards=(e.work/"oracle/guards.lsrk").read_bytes()
        replay=(e.work/"tests").read_bytes()
        assert guards and replay.endswith(guards)
        tests=replay[:-len(guards)]+tests
    if stem=="executor":
        header=Path("clock.lsrk").read_bytes()+e.units["sink.lsrk"]
        files.update({k:v for k,v in e.deps.items() if k in ("update_source.lsrk","display_update.lsrk","device_fault.lsrk")})
        header=b''.join(line for line in Path("sink.lsrk").read_bytes().splitlines(True) if line.startswith(b'from "'))+header
    if stem=="task": header=e.units["worker.lsrk"]
    if stem=="session":
        header=Path("clock.lsrk").read_bytes()+b"\n".join(e.units[k+".lsrk"] for k in ("sink","executor","recovery"))
    if stem=="mode": header=Path("../core/timing.lsrk").read_bytes()
    if stem=="registry": header=Path("../core/timing.lsrk").read_bytes()+e.units["mode.lsrk"]
    files.update(prefix=header,tests=f.test_exports(tests))
    cmds=f.commands("cat "+name+" prefix tests > mutated.lsrk && " if stem!="executor" else "cat prefix "+name+" tests > mutated.lsrk && ")
    if stem in ("mode","sink","registry","session","task"):
        cmds=f.commands('grep "^from " '+name+' > mutated.lsrk && cat prefix >> mutated.lsrk && grep -v "^from " '+name+' >> mutated.lsrk && cat tests >> mutated.lsrk && ')
    key="clock/"+stem
    path=Path("oracle",stem+"-sweep.json")
    if path.exists():
        item=json.loads(path.read_text())
        if f.matches(key,item,files,cmds):
            f.reuse(key,item)
            return item
    data,bad=campaign(key,name,files,cmds)
    print(name,bad,flush=True)
    data["equivalent"]=bad
    path.write_text(json.dumps(data,indent=2)+"\n")
    return data

if __name__=="__main__":
    for name in targets: sweep(name)

def verify():
    with Path("oracle/mutation-survivors.tsv").open() as h:
        reasons={(v["file"],v["line"],v["was"],v["became"]) for v in csv.DictReader(h,delimiter="\t") if v["reason"]}
    results={}
    found=set()
    for name in e.units:
        item=sweep(Path(name).stem)
        for v in item["equivalent"]:
            found.add((v["file"],v["line"],v["was"],v["became"]))
        results[name]={k:item[k] for k in ("compiler","inputs_sha256","seeded","refused","equivalent")}
    if found!=reasons: print("unresolved sweep rows",found^reasons,flush=True)
    return dict(files=results,unresolved=sorted(found^reasons))
