"""Build the landed production sources and run each independent check in TSV order."""
import csv
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import traceback

from check import build,game,root,laser,run,evidence,wasm_linker
from imports import experiment
from join import library, paths, headers
from partition import check


def write():
    data=json.dumps(evidence,indent=2)+"\n"
    Path("combined.json").write_text(data)
    # An interruption must not leave a passing record from an earlier run.
    if evidence["mode"]=="all":
        Path("evidence.json").write_text(data)


def joined(groups):
    sources=[p for g in groups for p in paths(g)]
    sources.extend(sorted(Path("mesh/exchange").glob("*.lsrk")))
    evidence["sources"]=list(dict.fromkeys(str(p) for p in sources))
    body=library(groups=groups,exchange=True)
    evidence["sha256"]=hashlib.sha256(body.encode()).hexdigest()
    (build/"combined.lsrk").write_text(body)
    for arch in ("native64","wasm32"):
        proof=json.loads(run(laser,"verify","combined.lsrk","--target="+arch,"--lean","--json"))
        assert proof["ok"] and proof["lean_certify_ok"]
        n=proof["lean_approved_sites"]
        evidence[arch]=dict(approved=n,residual=proof["lean_total_sites"]-n)
    run(laser,"build","combined.lsrk","--release","--lean","--emit-abi","combined_abi")
    run("clang","-std=c11","-O3","-ffp-contract=off","-c","combined_abi/combined.c","-o","combined.o")
    run(laser,"build","combined.lsrk","--target=wasm32","--release","--lean","-o","combined.wasm")
    print("Joined",groups,evidence["native64"],evidence["wasm32"],flush=True)


def group_check(group,fast):
    env=os.environ.copy()
    folder=root/group
    if group=="rotation":
        cmd=["bash","check.sh"]
        if fast:
            cmd.append("differential")
            env["P3_EVIDENCE"]=str(build/"rotation.json")
    else:
        cmd=["bash","check.sh"]
        if (group=="mesh" or (folder/"oracle/project.py").exists()) and not fast:
            cmd.append("integrated")
        env["P3_BUILD"]=str(build/"groups"/group)
        Path(env["P3_BUILD"]).mkdir(parents=True,exist_ok=True)
        env.pop("P3_EVIDENCE",None)
    log=build/(group+".log")
    with log.open("w") as out:
        p=subprocess.run(cmd,env=env,cwd=folder,stdout=out,stderr=subprocess.STDOUT)
    result=dict(command=cmd,exit=p.returncode)
    if p.returncode:
        output=log.read_text(errors="replace")[-4000:]
        for path,var in [(build,"$BUILD"),(game,"$RUST_TREE/game"),(root,"$CRATE")]:
            output=output.replace(str(path),var)
        result["tail"]=output
        print(output,flush=True)
    print(group,"exit",p.returncode,flush=True)
    return result


def main():
    mode=sys.argv[1] if len(sys.argv)>1 else "all"
    assert mode in ("build-joined","joined","all")
    evidence["mode"]=mode
    evidence["assignment"]=check(game)
    rows=list(csv.DictReader(open("GROUPS.tsv"),delimiter="\t"))
    present=[row["group"] for row in rows if Path(row["group"]).is_dir()]
    groups=[g for g in present if (Path(g)/"join").is_file()]
    checks=[g for g in present if (Path(g)/"check.sh").is_file()]
    issues=[g for g in present if g not in groups or g not in checks]
    evidence.update(landed=present,missing_join_or_check=issues,checks={},pending=list(checks) if mode!="build-joined" else [],passed=False)
    write()
    if issues:
        print("Missing join or check.sh",issues,flush=True)
    passed=not issues
    wasm_linker()
    (build/"fields.lsrk").write_text(headers())
    for action in ("joins","imports","shared","contact"):
        try:
            if action=="joins":
                joined(groups)
            elif action=="contact":
                from contact_limits import limits
                evidence["contact_limits"]=limits()
            elif action=="shared":
                subprocess.run(["bash","shared/check.sh"],check=True)
                direct=json.loads(Path("shared/evidence.json").read_bytes())
                assert direct["compiler"]==evidence["compiler"] and direct["modules"]
                evidence["shared"]=direct["modules"]
            else:
                probes=experiment(build/"imports")
                Path("imports.json").write_text(json.dumps(probes,indent=2)+"\n")
                evidence["imports"]={k:v for k,v in probes.items() if k!="declarations"}
                print("Imports",probes["tests"],"of",probes["records"],"records",flush=True)
        except Exception as exc:
            traceback.print_exc()
            evidence[action+"_error"]=str(exc).replace(str(build),"$BUILD")
            passed=False
        write()
    if mode!="build-joined":
        for g in checks:
            result=group_check(g,mode=="joined")
            evidence["checks"][g]=result
            evidence["pending"].remove(g)
            passed &= result["exit"]==0
            write()
    evidence["passed"]=passed
    if mode=="all":
        evidence["group_evidence"]={}
        for group in checks:
            path=Path(group)/"evidence.json"
            if path.is_file():
                data=path.read_bytes()
                evidence["group_evidence"][group]=dict(path=str(path),
                    sha256=hashlib.sha256(data).hexdigest())
    write()
    return int(not passed)


if __name__=="__main__":
    sys.exit(main())
