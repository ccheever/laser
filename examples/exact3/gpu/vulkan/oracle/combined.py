"""Check each available writer, then link the declared production sources in DAG order."""
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys

from schema import generate

S = Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"vulkan_join"
S.mkdir(parents=True,exist_ok=True)
laser = os.environ["LASER"]
commands = []
root = Path.cwd()


def run(args, name, *, cwd=root, group=None):
    env = dict(os.environ)
    if group:
        for var in ("S","TMPDIR"):
            env.pop(var,None)
        temp = S/("tmp_"+group)
        temp.mkdir(exist_ok=True)
        env["TMPDIR"] = str(temp)
    cmd = " ".join(map(str,args)).replace(str(S),"$JOIN").replace(laser,"$LASER")
    print(cwd.name,cmd,flush=True)
    with (S/(name+".log")).open("w") as log:
        proc = subprocess.run(args,stdout=log,stderr=subprocess.STDOUT,cwd=cwd,env=env)
    output = (S/(name+".log")).read_text()
    commands.append(dict(directory="$JOIN" if cwd==S else str(cwd.relative_to(root)),command=cmd,exit=proc.returncode))
    if proc.returncode:
        print(output[-3500:],file=sys.stderr)
        raise SystemExit(proc.returncode)
    return output


def providers(group):
    # One copy per dependency even if several groups consume it.
    if group=="core":
        table = Path("vendor/device/table.lsrk").read_text()
        at = table.index("pub fn gd_has(")
        yield "base/005/radix",Path("vendor/base/005/radix.lsrk").read_text()
        yield "device/gd_has",table[at:table.index("\n\n",at)]
    if group=="workers":
        names = Path("vendor/manifest/bytes.lsrk").read_text().splitlines()
        yield "manifest/space",next(line for line in names if line.startswith("const GM_SPACE:"))
        yield "manifest/hash",Path("vendor/manifest/hash.lsrk").read_text()


def combine(rows):
    schema = generate(S)
    assert schema["records"]>=64
    result = json.loads(run([laser,"test",S/"consumer.lsrk","--json"],"schema"))
    assert result["ok"] and result["passed"]==schema["records"] and len(result["arms"])==3
    schema.update(passed=result["passed"],arms=result["arms"])
    run([laser,"build",S/"consumer.lsrk","--target=native64","--release","--lean"],"schema_native64",cwd=S)
    parts = {}
    files = []
    order = []
    for item in rows:
        group = item["group"]
        folder = Path(group)
        if not folder.is_dir():
            continue
        join = folder/"join.txt"
        if not join.exists():
            # An oracle-only group may have no production K.
            assert not list(folder.glob("*.lsrk")),f"{group} needs a join.txt for its production sources"
            continue
        order.append(group)
        for key,source in providers(group):
            parts.setdefault(key,source)
        for name in join.read_text().splitlines():
            if not name.strip() or name.startswith("#"):
                continue
            path = folder/name
            assert path.resolve().is_relative_to(folder.resolve()) and path.suffix==".lsrk"
            assert path not in files
            files.append(path)
    bodies = []
    for path in files:
        body = re.sub(r'^from "[^"]+\.lsrk" import [^\n]+$',"",path.read_text(),flags=re.M)
        bodies.append("// "+str(path)+"\n"+body)
    source = "\n\n".join([*parts.values(),*bodies])+"\n"
    types = re.findall(r"^pub record (\w+):",Path("shared.lsrk").read_text(),re.M)
    code = re.sub(r'//[^\n]*|"(?:[^"\\]|\\.)*"',"",source)
    used = [t for t in types if re.search(r"\b"+t+r"\b",code)]
    source = 'from "shared.lsrk" import '+", ".join(used)+"\n"+source
    (S/"vulkan.lsrk").write_text(source)
    out = run([laser,"build",S/"vulkan.lsrk","--lean","--release","--emit-abi",S/"abi",
               "--static-lib",S/"libvulkan.a"],"joined")
    print(out.splitlines()[0],flush=True)
    match = re.search(r"LEAN (\d+)/(\d+)",out)
    assert match and (S/"libvulkan.a").stat().st_size>0
    return dict(order=order,sources=list(map(str,files)),providers=list(parts),schema=schema,
                approved=int(match[1]),sites=int(match[2]),sha256=hashlib.sha256(source.encode()).hexdigest())


def main():
    with open("GROUPS.tsv") as f:
        rows = list(csv.DictReader(f,delimiter="\t"))
    full = sys.argv[1:]==["check"]
    checks = {}
    failures = []
    for row in rows:
        group = row["group"]
        path = Path(group)
        if not path.is_dir():
            checks[group]="not landed"
            continue
        if not full:
            continue
        try:
            if group=="core":
                run(["python3","oracle/check.py","check"],"core")
                evidence=Path("evidence.json")
            else:
                assert (path/"check.sh").is_file(),f"missing {path}/check.sh"
                run(["./check.sh"],group,cwd=root/path,group=group)
                evidence=path/"evidence.json"
            checks[group]=dict(exit=0)
            if evidence.is_file():
                checks[group]["evidence_sha256"]=hashlib.sha256(evidence.read_bytes()).hexdigest()
        except (AssertionError,SystemExit,OSError) as err:
            failures.append(f"{group}: {err}")
            checks[group]=dict(error=str(err))
    combined = combine(rows)
    if failures:
        sys.exit("\n".join(failures))
    if full:
        data = dict(exact3=os.environ["EXACT3_PIN"],compiler=os.environ["K_PIN"],
                    groups=checks,joined=combined,commands=commands)
        Path("combined-evidence.json").write_text(json.dumps(data,indent=2)+"\n")


if __name__=="__main__":
    main()
