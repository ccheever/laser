import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import probe

CASES="discover leases dispose shutdown named fresh automation retry exhaust cleanup no-create borrowed restart recover checkpoint invalid commands events reinstall pure cli created start paths cli-rows".split()

def traces(work,tree,env,record=False):
    linked="DEVICE_ABI" in env
    example=Path("oracle/trace.rs").read_text()
    if linked:
        env=dict(env,DEVICE_ABI=probe.bindings(work))
    else:
        # Publication dereferences to Product. Exercise the stock function
        # body without constructing the build system's private output lock.
        src=(tree/"apple/tool/src/interactive.rs").read_text()
        part=src[src.index("pub fn launch_interactive("):src.index("/// Spawn a PID")]
        example+="\nuse exact_apple_tool::simulator;\n"+part.replace("launch_interactive(","launch_product(").replace("&Publication","&exact_apple_tool::build::Product")
    (tree/"apple/tool/examples/device_trace.rs").write_text(example)
    build=["cargo","build","--offline","--locked","-p","exact-apple-tool","--example","device_trace"]
    with (work/(tree.name+"-trace.log")).open("w") as log:
        subprocess.run(build,cwd=tree,env=env,stdout=log,stderr=log,check=True)
    exe=Path(env["CARGO_TARGET_DIR"])/"debug/examples/device_trace"
    inventory=tree/"apple/tool/tests/fixtures/simctl-inventory.json"
    pin=[json.loads(row) for row in open("oracle/vectors.jsonl") if row.startswith('["constant"')]
    results={}
    witnesses={}
    refused=[]
    with tempfile.TemporaryDirectory(dir=work) as scratch:
        root=Path(scratch)
        mock=root/"xcrun"
        mock.write_text("#!"+sys.executable+"\n"+Path("oracle/xcrun.py").read_text())
        mock.chmod(0o700)
        # No system executable is on PATH. The launch response is invalid
        # for Simulator::start, so there is no positive owned PID.
        def run(case,skip=None):
            temp=root/(skip or case)
            temp.mkdir()
            (temp/"Documents").mkdir()
            if case=="cli-rows":
                item=temp/"Documents/record"
                item.mkdir()
                (item/"lease.json").write_text('{"z":false,"a":[1,2.75,null,-0.0,{"u":"☺"}],"z":true}')
            pool=temp/".cache/exact3/simulator-pool-v1"
            pool.mkdir(parents=True)
            (pool/"held.json").write_text('{"id":"held"}')
            log=temp/"calls"
            log.touch()
            child=dict(PATH=scratch,HOME=str(temp),TMPDIR=str(temp),DEVICE_CASE=case,
                       EXACT_SHOW_SIMULATOR="0",INVENTORY=str(inventory),RUNTIME_ID=pin[0][2],DEVICE_TYPE=pin[1][2])
            if case=="borrowed": child["EXACT_TEST_BOOTED_SIMULATOR"]="held"
            if skip: child["DEVICE_SKIP"]=skip
            answer=subprocess.run([str(exe),"leases",str(temp/"Documents")],env=child,timeout=30,capture_output=True,text=True,cwd=temp)
            calls=log.read_text().replace(str(tree),"$TREE")
            if case=="created": calls=re.sub(r"exact3-applier-\d+","exact3-applier-PID",calls)
            return answer,dict(answer=answer.stdout.strip(),calls=list(map(json.loads,calls.splitlines())))
        for case in CASES:
            answer,results[case]=run(case)
            assert answer.returncode==0,(case,answer.stderr[-500:])
            if linked: witnesses[case]=sorted(probe.calls(answer))
        if linked:
            expected=Path("oracle/witnesses.json")
            seen=set().union(*witnesses.values())
            missing=probe.entries(tree)-seen
            assert not missing,sorted(missing)
            if record: expected.write_text(json.dumps(witnesses,indent=2)+"\n")
            needed=json.loads(expected.read_text())
            assert witnesses==needed,"adapter call set changed"
            for name in sorted(seen):
                case=min((c for c in CASES if name in needed[c]),key=lambda c:len(results[c]["calls"]))
                fault,actual=run(case,name)
                assert f"bypass {name}" in fault.stderr and fault.returncode in [0,78],(case,name,fault.stderr)
                if name=="at_parse_launch_pid": assert actual==results[case]
                assert name not in probe.calls(fault) and set(needed[case])!=probe.calls(fault)
                refused.append(name)
            print("adapter bypasses refused",len(refused),flush=True)
    return results,refused
