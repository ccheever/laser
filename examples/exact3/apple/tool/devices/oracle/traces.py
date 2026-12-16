import json
import os
from pathlib import Path
import re
import subprocess
import sys
import shutil
import tempfile
import probe

CASES="discover leases dispose shutdown named fresh automation retry exhaust cleanup no-create borrowed restart recover checkpoint invalid commands events reinstall pure cli created start paths cli-rows".split()

def expected_traces():
    expected=json.loads(Path("oracle/traces.json").read_text())
    if sys.platform!="darwin":
        # Stock installed_on returns an empty set without querying simctl.
        discover=expected["discover"]
        assert discover["calls"].pop(1)[1]=="get_app_container"
        discover["answer"]=discover["answer"].replace(r'{\"human\"}', '{}')
    return expected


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
    replaced=[]
    with tempfile.TemporaryDirectory(dir=work) as scratch:
        root=Path(scratch)
        mock=root/"xcrun"
        mock.write_text("#!"+sys.executable+"\n"+Path("oracle/xcrun.py").read_text())
        mock.chmod(0o700)
        # No system executable is on PATH. The launch response is invalid
        # for Simulator::start, so there is no positive owned PID.
        def run(case,skip=None,replace=False):
            temp=root/case
            tape=root/(case+"-tape")
            if skip:
                shutil.rmtree(temp)
            else:
                tape.mkdir()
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
            child=dict(DEVICE_TAPE=str(tape),PATH=scratch,HOME=str(temp),TMPDIR=str(temp),DEVICE_CASE=case,
                       EXACT_SHOW_SIMULATOR="0",INVENTORY=str(inventory),RUNTIME_ID=pin[0][2],DEVICE_TYPE=pin[1][2])
            if case=="borrowed": child["EXACT_TEST_BOOTED_SIMULATOR"]="held"
            if skip: child["DEVICE_REPLACE" if replace else "DEVICE_SKIP"]=skip
            answer=subprocess.run([str(exe),"leases",str(temp/"Documents")],env=child,timeout=30,capture_output=True,text=True,cwd=temp)
            calls=log.read_text().replace(str(tree),"$TREE")
            if case=="created": calls=re.sub(r"exact3-applier-\d+","exact3-applier-PID",calls)
            return answer,dict(answer=answer.stdout.strip(),calls=list(map(json.loads,calls.splitlines())))
        for case in CASES:
            answer,results[case]=run(case)
            assert answer.returncode==0,(case,answer.stderr[-500:])
            if linked:
                assert not probe.missing(answer), (case,probe.missing(answer))
                witnesses[case]=sorted(probe.calls(answer))
        if linked:
            expected=Path("oracle/witnesses.json")
            seen=set().union(*witnesses.values())
            assert probe.entries(tree)==seen, sorted(probe.entries(tree)^seen)
            assert results==expected_traces(), "trace differs from stock"
            if record: expected.write_text(json.dumps(witnesses,indent=2)+"\n")
            needed=json.loads(expected.read_text())
            assert witnesses==needed,"adapter call set changed"
            for name in sorted(seen):
                case=min((c for c in CASES if name in needed[c]),key=lambda c:len(results[c]["calls"]))
                fault,actual=run(case,name)
                assert fault.returncode==0 and actual==results[case],(case,name,fault.stderr[-650:],actual)
                assert probe.missing(fault)=={name:1}, (case,name,probe.missing(fault))
                assert probe.calls(fault,"request")-probe.calls(fault,"completed")=={name:1}
                refused.append(name)
                fault,actual=run(case,name,True)
                assert fault.returncode==0 and actual==results[case],(case,name,fault.stderr[-650:],actual)
                assert probe.calls(fault,"completed")==probe.calls(fault,"request")
                assert probe.missing(fault)=={name:1}, (case,name,probe.missing(fault))
                replaced.append(name)
            print("adapter bypasses refused",len(refused),"replacements refused",len(replaced),flush=True)
    return results,refused,replaced
