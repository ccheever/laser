"""Portable decisions from cfg(windows) methods, with scripted host completions."""
import json
from pathlib import Path
import re
import shutil


def check(run, tmp, rust, laser, phase, *, build_only=False, wasm=False):
    work = tmp/"windows"
    work.mkdir(exist_ok=True)
    shutil.copyfile("windows/fields.lsrk", work/"fields.lsrk")
    for path in sorted(Path("windows").glob("*.lsrk")):
        if path.name=="fields.lsrk":
            continue
        name = path.stem
        module = work/path.name
        shutil.copyfile(path, module)
        run(laser,"build",module,"--target=native64","--release","--lean","--emit-abi",work/name)
        if build_only:
            continue
        # The oracle contains host doubles and harness code only. Insert the
        # exact method bodies from the pinned source, including their guards.
        lines = (rust/"fs/src"/(name+".rs")).read_text().splitlines(keepends=True)
        harness = Path("oracle/windows",name+".rs").read_text()
        spans = []
        def original(match):
            first,last = map(int,match.groups())
            spans.append([first,last])
            return "".join(lines[first-1:last])
        harness = re.sub(r"(?m)^// ORIGINAL (\d+)-(\d+)$",original,harness)
        assert spans
        source = work/(name+".rs")
        source.write_text(Path("oracle/windows/trace.rs").read_text()+harness)
        run("rustc","--edition=2021",source,"-o",work/"reference")
        tests = run(work/"reference").rstrip()+"\n"
        Path("oracle/windows",name+".txt").write_text(tests)
        names = re.findall(r"(?m)^pub fn (\w+)\(",module.read_text())
        replay = work/"client.lsrk"
        replay.write_text('from "fields.lsrk" import EfsWinStep\n'+
                          f'from "{path.name}" import {", ".join(names)}\n\n'+tests)
        result = json.loads(run(laser,"test",replay,"--json"))
        assert set(result["arms"])=={"native-o3","native-asan-ubsan","pilot"}
        assert result["ok"] and result["passed"]==tests.count("pub fn test_efs_")>0
        row = dict(rust_spans=spans, passed=result["passed"], arms=result["arms"])
        phase[name] = row
        for target in ("native64","wasm32"):
            proof=json.loads(run(laser,"verify",module,"--target="+target,"--lean","--json"))
            assert proof["ok"] and proof["lean_certify_ok"]
            n=proof["lean_approved_sites"]
            row[target]=dict(approved=n,residual=proof["lean_total_sites"]-n)
        if wasm:
            run(laser,"build",replay,"--target=wasm32","--lean","--release","-o",work/"client.wasm")
            row["node"]=int(run("node","oracle/wasm.js",work/"client.wasm").split()[-1])
            assert row["node"]==row["passed"]
        # A skipped transition leaves the caller's state unchanged. Prove each
        # exported body is observed, using the same real module imports.
        row["bypass"]={}
        for fn in names:
            body=path.read_text()
            pattern=r"(?m)^(pub fn "+fn+r"\(.*\) -> (\w+):\n)(?:\t.*\n)+"
            def omit(match):
                return match[1]+"\treturn "+("false" if match[2]=="bool" else "0")+"\n"
            changed,count=re.subn(pattern,omit,body)
            assert count==1
            module.write_text(changed)
            failed=json.loads(run(laser,"test",replay,"--json",reject=True))
            assert failed["failed"]>0
            row["bypass"][fn]=failed["failed"]
        shutil.copyfile(path,module)
        print(name,row,flush=True)
