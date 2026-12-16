"""Only scratch sources receive the projection. Preserve all stock failures."""
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
from adapter.install import install
from browser import browser
from counts import totals
from typescript import configure

packages=("exact-session","exact-session-host-engine")


def cargo(work,build,label,args,section):
    cmd=["cargo",args[0],"--offline","--locked",*args[1:]]
    section.setdefault("commands",[]).append(" ".join(cmd))
    print(label," ".join(cmd),flush=True)
    log=build/(label+".log")
    with log.open("w") as output:
        p=subprocess.run(cmd,cwd=work,stdout=output,stderr=subprocess.STDOUT,text=True)
    return p.returncode,log.read_text()


def suite(work,build,stage,linked):
    if linked:
        from live import capture
        stage["live"]=capture(work,build)
        (build/"live.json").write_text(json.dumps(stage["live"],indent=2)+"\n")
        install(work,build)
        from harvest import harvest
        linked_vectors=harvest(work,build)
        assert linked_vectors==Path("oracle/journal.tsv").read_text()
        stage["linked_vectors"]=len(linked_vectors.splitlines())
        stage["vector_command"]="cargo test --offline --locked -p exact-session --lib hosts::hosting_vectors"
    prefix="linked_" if linked else "stock_"
    stage["browser"]=browser(work)
    os.environ["EXACT_SESSION_TEST_PREBUILT"]="1"
    os.environ["CARGO_NET_OFFLINE"]="true"
    os.environ.pop("RUST_TEST_THREADS",None)
    os.environ.pop("EXACT_VERIFY_TEST_BINARY",None)
    configure(os.environ,build)
    def clean(text):
        return text.replace(str(work),"$TREE").replace(str(build.parent),"$TARGET").replace(os.environ["TMPDIR"],"$TMP")
    code,out=cargo(work,build,prefix+"cli",["build","-p","exact-cli","--bins"],stage)
    stage["cli"]=dict(exit=code)
    if code:
        stage["cli"]["output"]=clean(out[-4000:])
    for pkg in packages:
        code,out=cargo(work,build,prefix+pkg,["test","--no-fail-fast","-p",pkg,"--","--test-threads=1"],stage)
        stats=totals(out)
        stats["exit"]=code
        stats["inventory"]=inventory(out)
        if code:
            blocks=re.findall(r"\nfailures:\n.*?test result: FAILED[^\n]*",out,re.S)
            stats["output"]=clean("\n".join(blocks) or out[-4500:])
        hosts=re.findall(r"^test (hosts::\S+) \.\.\. (ok|FAILED|ignored)",out,re.M)
        if hosts:
            stats["hosts"]={name:status for name,status in hosts}
        stage[pkg]=stats
        print(prefix,pkg,{key:value for key,value in stats.items() if key not in ("output","hosts")},flush=True)
    return stage


def inventory(output):
    # Ignore status for each name but retain duplicate tests and nested invocations.
    names=sorted(re.findall(r"^test (.*?) \.\.\. (?:ok|FAILED|ignored)",output,re.M))
    return hashlib.sha256("\n".join(names).encode()).hexdigest() if names else None


def compatible(before,after):
    def ran(s):
        return (s["inventory"] and s["passed"]>0 and len(s["cases_failed"])==s["failed"]
                and s["exit"]==(101 if s["failed"] else 0))
    return bool(ran(before) and ran(after)
                and before["inventory"]==after["inventory"]
                and before["ignored"]==after["ignored"]
                and before["passed"]+before["failed"]==after["passed"]+after["failed"]
                and not (Counter(after["cases_failed"])-Counter(before["cases_failed"])))


def regression_gate(stock,linked):
    # A regression must fail even when another case recovers.
    sample=dict(inventory="same",passed=1,failed=1,ignored=0,exit=101,cases_failed=["one"])
    assert compatible(sample,sample)
    for change in (dict(cases_failed=["two"]),dict(inventory=None),dict(exit=1),dict(passed=0)):
        assert not compatible(sample,{**sample,**change})
    return (all(s["cli"]["exit"]==0 for s in (stock,linked))
            and all(compatible(stock[pkg],linked[pkg]) for pkg in packages))


def compare(stock,linked):
    for pkg in packages:
        before=set(stock[pkg]["cases_failed"])
        after=set(linked[pkg]["cases_failed"])
        linked[pkg]["only_with_k"]=sorted(after-before)
        linked[pkg]["only_in_stock"]=sorted(before-after)
    return all(stage[k]["exit"]==0 for stage in (stock,linked) for k in ("cli",*packages))


if __name__=="__main__":
    import sys
    build=Path(os.environ["CARGO_TARGET_DIR"])/"hosting"
    group=sys.argv[1]
    report=suite(build/"tree",build,{},group=="linked")
    (build/(group+".json")).write_text(json.dumps(report,indent=2)+"\n")
