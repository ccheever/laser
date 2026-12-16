"""Scratch-only workspace, unmodified libtest sources and dependent."""
from pathlib import Path
import os, re, shutil, subprocess, json, sys

def workspace(work,tree):
    dst=work/"exact3"
    if dst.exists():
        if not (work/"measure-copy").exists(): raise RuntimeError("foreign workspace")
        shutil.rmtree(dst)
    (work/"measure-copy").touch()
    def skip(directory,names):
        if Path(directory)==tree:
            return {".git","target"} | {x for x in names if work.is_relative_to(tree/x)}
        return set()
    shutil.copytree(tree,dst,symlinks=True,ignore=skip)
    subprocess.run(["git","init","-q"],cwd=dst,check=True)
    return dst

def isolated(work):
    env=os.environ.copy()
    env.setdefault("CARGO_HOME",str(Path.home()/".cargo"))
    env.setdefault("RUSTUP_HOME",str(Path.home()/".rustup"))
    home=work/"home"
    home.mkdir(exist_ok=True)
    tmp=work/"tmp"
    tmp.mkdir(exist_ok=True)
    env.update(HOME=str(home),MEASURE_WORK=str(work),TMPDIR=str(tmp),
               CLANG_MODULE_CACHE_PATH=str(home/"clang"),SWIFT_MODULECACHE_PATH=str(home/"swift"))
    env["CARGO_TARGET_DIR"]=str(work/"integration-target")
    return env

def suite(work,root,package,name,opts,tests):
    cmd=["cargo","test","--offline","--locked","-p",package,*opts,"--","--test-threads=1",*tests]
    path=work/(name+".log")
    with path.open("w") as out:
        proc=subprocess.run(cmd,cwd=root,env=isolated(work),stdout=out,stderr=subprocess.STDOUT)
    log=path.read_text(errors="replace")
    rows=re.findall(r"test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out",log)
    if "--lib" in opts: rows=rows[-1:]
    result=dict(command=" ".join(cmd),exit=proc.returncode)
    for i,k in enumerate(["passed","failed","ignored","measured","filtered"]):
        result[k]=sum(int(r[i]) for r in rows)
    if not rows or proc.returncode:
        result["output"]=log[log.rfind("\nfailures:\n\n---- ") if "\nfailures:\n\n---- " in log else -2400:].strip().replace(str(work),"$WORK")
        result["output"]=re.sub(r"\(\d+\) panicked","panicked",result["output"])
        if not rows and proc.returncode==0: raise RuntimeError("missing libtest result")
    print(name,result,flush=True)
    return result

def suites(work,root,tag):
    omit=["--skip","terminating_an_exited_process_is_done_and_a_refused_signal_is_not"]
    answer={}
    for target,opts,filters in [("lib",["--lib"],omit),("launch",["--test","launch"],[]),("ratchets",["--test","ratchets"],[])]:
        answer[target]=suite(work,root,"exact-apple-tool",tag+target,opts,filters)
    if sys.platform=="darwin":
        answer["dependent"]=suite(work,root,"exact-macos",tag+"dependent",["--no-fail-fast"],[])
    else:
        answer["dependent"]=suite(work,root,"exact-session-ios",tag+"dependent",["--lib"],[])
    (work/(tag+".json")).write_text(json.dumps(answer,indent=2))
    return answer
