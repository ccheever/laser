"""Inject at individual system calls of a single foreground child.

Both builds start from a fresh signed test directory. Nothing in delivery,
trust, or the test fixtures is instrumented. Use the same input again in a
new process to check visible state, boot classification and retry.
"""
from pathlib import Path
from collections import Counter
import difflib, hashlib, json, os, re, shutil, subprocess, sys

work=Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"delivery-verified"
cwd=work/"trace"
cwd.mkdir(exist_ok=True)
env=dict(os.environ,TMPDIR=str(cwd))
events="openat,read,write,fsync,renameat,unlink,unlinkat,flock,mkdir,mkdirat,getdents64,statx,close,readlink,readlinkat,newfstatat,fcntl,fstat,pwrite64,fdatasync"
digest=lambda data:hashlib.sha256(data).hexdigest()


def normalize(line):
    line=line.replace(str(cwd),"$trial")
    line=re.sub(r"\.tmp[A-Za-z0-9]{6}",".tmpNAME",line)
    line=re.sub(r"\d+-\d{12,}-\d+","TRANSFER",line)
    line=re.sub(r"\b\d+<","fd<",line)
    line=re.sub(r"0x[0-9a-f]{6,}","ADDR",line)
    line=re.sub(r"stx_(?:ino|mnt_id)=\d+","id",line)
    line=re.sub(r"stx_\w+time=\{[^}]*\}","time",line)
    line=re.sub(r"thread 'main' \(\d+\)","thread 'main' (PID)",line)
    line=re.sub(r"pipe:\[\d+\]","pipe:[id]",line)
    return line


def disk():
    return sorted((normalize(str(f.relative_to(cwd))),digest(f.read_bytes()) if f.is_file() else "dir")
                  for f in (cwd/"store").rglob("*"))


def execute(build,mode,point=None,fault=None):
    if mode!="reopen" and (cwd/"store").exists():
        shutil.rmtree(cwd/"store")
    log=cwd/"log"
    cmd=["strace","-qq","-yy","-s","16384","-o",str(log),"-e","trace="+events]
    if point:
        name,ordinal=point
        what="error=EIO" if fault=="error" else "error=EIO:signal=SIGKILL"
        cmd+=["-e",f"inject={name}:{what}:when={ordinal}"]
    p=subprocess.run(cmd+[work/build,mode],env=env,cwd=cwd,text=True,capture_output=True)
    lines=log.read_text().splitlines()
    start=next(i for i,s in enumerate(lines) if "TRACE_BEGIN" in s)
    end=next((i for i,s in enumerate(lines) if "TRACE_END" in s),len(lines))
    assert "TRACE_BEGIN" in p.stderr,p
    if fault=="crash":
        assert p.returncode==-9 and "TRACE_END" not in p.stderr,(point,p)
    elif fault=="error" and point[0]=="close" and p.returncode==101:
        # std::fs::ReadDir panics on EIO from closedir. Preserve the panic,
        # unwinding trace and restart in the comparison.
        assert "unexpected error during closedir" in p.stderr,p
    else:
        assert p.returncode==0 and "TRACE_END" in p.stderr,(point,p)
    if point:
        assert (fault=="crash" and lines[-2].startswith(point[0]+"(") and lines[-2].endswith("= ?")) or any("INJECTED" in s for s in lines[start+1:]),(point,p)
    trace=[]
    probes=[]
    counts=Counter()
    for i,line in enumerate(lines[:end]):
        name=line.partition("(")[0]
        counts[name]+=1
        if i<=start or name not in events.split(","):
            continue
        probes.append((name,counts[name]))
        normalized=normalize(line)
        if name in ("write","read"):
            normalized=re.sub(r'".*"',lambda m:digest(m[0].encode()),normalized)
        trace.append(normalized)
    out=p.stdout.strip() if p.returncode!=101 else p.stderr.strip()
    answer=dict(result=normalize(out),exit=p.returncode,trace=trace,visible=disk())
    if mode!="reopen":
        _,answer["restart"]=execute(build,"reopen")
    for temp in cwd.glob(".tmp*"):
        if temp.is_dir(): shutil.rmtree(temp)
    return probes,answer


def compare(mode,point=None,fault=None):
    probes,reference=execute("reference",mode,point,fault)
    _,hybrid=execute("hybrid",mode,point,fault)
    # Directory enumeration is unsorted. A failed cleanup can leave an
    # abandoned transfer beside a live one. Require both implementations
    # to exhibit every observed order, comparing complete traces for each.
    schedules=[reference]
    if hybrid!=reference and "/store/tmp/TRANSFER/pin>" in str(reference):
        observed=[[reference],[hybrid]]
        for k in range(24):
            if all(x in observed[1] for x in observed[0]) and all(x in observed[0] for x in observed[1]):
                schedules=observed[0]
                hybrid=reference
                break
            for n,build in enumerate(("reference","hybrid")):
                _,sample=execute(build,mode,point,fault)
                if sample not in observed[n]:
                    observed[n].append(sample)
    if hybrid!=reference:
        for name,obj in [("reference",reference),("hybrid",hybrid)]:
            (cwd/(name+".json")).write_text(json.dumps(obj,indent=2))
        diff=list(difflib.unified_diff(json.dumps(reference,indent=2).splitlines(),
                                      json.dumps(hybrid,indent=2).splitlines(),n=1))
        raise AssertionError((mode,point,fault,"\n".join(diff[:16])))
    row=[mode,point,fault,len(reference["trace"]),reference["result"],
         sorted(digest(json.dumps(x,sort_keys=True).encode()) for x in schedules),
         len(reference["restart"]["trace"]),reference["restart"]["result"]]
    return probes,row


def compare_point(point):
    return [compare("full",point,fault)[1] for fault in ("error","crash")]


def assign_directory():
    global cwd,env
    import multiprocessing
    cwd=work/("trace"+str(multiprocessing.current_process()._identity[0]))
    cwd.mkdir(exist_ok=True)
    env=dict(os.environ,TMPDIR=str(cwd))


if __name__=="__main__":
    probes,baseline=compare("full")
    assert baseline[4]=="Ok(())"
    _,cancel=compare("cancel")
    assert cancel[4]=="Err(StaleRelease)",cancel
    rows=[baseline,cancel]
    if len(sys.argv)>1: probes=probes[:int(sys.argv[1])]
    import multiprocessing
    with multiprocessing.get_context("fork").Pool(2,initializer=assign_directory) as pool:
        for i,pair in enumerate(pool.imap(compare_point,probes)):
            rows.extend(pair)
            if i%20==0:
                (work/"trace-progress").write_text(f"{i+1}/{len(probes)}\n")
                print(i,len(probes),flush=True)
    if len(sys.argv)==1:
        Path("oracle/journey.jsonl").write_text("".join(json.dumps(r)+"\n" for r in rows))
    print(json.dumps(dict(scenarios=len(rows),errors=len(probes),crashes=len(probes),
                          cancellation=1,requests=dict(Counter(p[0] for p in probes)))))
