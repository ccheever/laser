"""Scratch-only workspace, unmodified libtest sources and dependent."""
from pathlib import Path
import os, re, shutil, subprocess, json, sys

def workspace(work,tree):
    dst=work/"exact3"
    if dst.exists():
        if not (work/"symbols-copy").exists(): raise RuntimeError("foreign workspace")
        shutil.rmtree(dst)
    (work/"symbols-copy").touch()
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
    tmp=Path(os.environ.get("LANE_ROOT",work))/"scratch"
    tmp.mkdir(exist_ok=True)
    env.update(HOME=str(home),SYMBOL_WORK=str(work),TMPDIR=str(tmp),
               CLANG_MODULE_CACHE_PATH=str(home/"clang"),SWIFT_MODULECACHE_PATH=str(home/"swift"))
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

def bindings(work):
    src=Path("oracle/adapter")
    shutil.copyfile(src/"constants.rs",work/"constants.rs")
    subprocess.run(["rustc","--edition=2021","constants.rs","-Lnative=.","-lstatic=symbols"],cwd=work,check=True)
    (work/"constants.inc").write_bytes(subprocess.check_output(["./constants"],cwd=work))

def install(work,root):
    bindings(work)
    tool=root/"apple/tool"
    for file,to in [("ledger.rs","src/ledger.rs"),("build.rs","build.rs")]:
        shutil.copyfile(Path("oracle/adapter")/file,tool/to)

def integrated(work,root):
    install(work,root)
    tests={}
    tests["ledger"]=suite(work,root,"exact-apple-tool","ledger",["--lib"],["ledger::tests::"])
    count=(root/"apple/tool/src/ledger_tests.rs").read_text().count("#[test]")
    if not tests["ledger"]["exit"] and tests["ledger"]["passed"]!=count:
        raise RuntimeError("ledger tests were not run in full")
    # Exercise the public scanner and classifier from the crate's own
    # test binaries, including live, dead-stripped and non-UTF-8 names.
    targets=["account_origin","native_input_links","ratchets","sign_in"]
    opts=["--no-fail-fast"]
    for target in targets:
        opts.extend(["--test",target])
    tests["consumers"]=suite(work,root,"exact-apple-tool","consumers",opts,[])
    tests["library"]=suite(work,root,"exact-apple-tool","library",["--lib"],["--skip","terminating_an_exited_process_is_done_and_a_refused_signal_is_not"])
    if sys.platform=="darwin":
        tests["dependent"]=suite(work,root,"exact-macos","dependent",["--no-fail-fast"],[])
    else:
        tests["dependent"]=suite(work,root,"exact-session-ios","dependent",["--lib"],[])
    return tests

def run_integration(work,tree,identity):
    root=workspace(work,tree)
    spec=["--skip","terminating_an_exited_process_is_done_and_a_refused_signal_is_not"]
    baseline=suite(work,root,"exact-apple-tool","baseline",["--lib"],spec)
    tests=integrated(work,root)
    assert (tree/"apple/tool/src/ledger_tests.rs").read_bytes()==(root/"apple/tool/src/ledger_tests.rs").read_bytes()
    result=dict(identity=identity,baseline=baseline,overlay=tests,claimed=False,
                skipped="The termination test targets PID 1, outside the permitted process set.")
    Path("integration.json").write_text(json.dumps(result,indent=2)+"\n")
    return result
