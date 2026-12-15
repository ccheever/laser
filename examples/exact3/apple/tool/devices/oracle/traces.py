import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

CASES="discover leases dispose shutdown named fresh automation retry exhaust cleanup no-create borrowed restart recover checkpoint invalid commands events reinstall".split()


def traces(work,tree,env):
    shutil.copyfile("oracle/trace.rs",tree/"apple/tool/examples/device_trace.rs")
    build=["cargo","build","--offline","--locked","-p","exact-apple-tool","--example","device_trace"]
    with (work/(tree.name+"-trace.log")).open("w") as log:
        subprocess.run(build,cwd=tree,env=env,stdout=log,stderr=log,check=True)
    exe=Path(env["CARGO_TARGET_DIR"])/"debug/examples/device_trace"
    inventory=tree/"apple/tool/tests/fixtures/simctl-inventory.json"
    pin=[json.loads(row) for row in open("oracle/vectors.jsonl") if row.startswith('["constant"')]
    results={}
    with tempfile.TemporaryDirectory(dir=work) as scratch:
        root=Path(scratch)
        mock=root/"xcrun"
        mock.write_text("#!"+sys.executable+"\n"+Path("oracle/xcrun.py").read_text())
        mock.chmod(0o700)
        # Only the executable above is on PATH. No SDK or simulator child
        # can run. No PID is launched, adopted or signalled by these cases.
        for case in CASES:
            temp=root/case
            temp.mkdir()
            pool=temp/".cache/exact3/simulator-pool-v1"
            pool.mkdir(parents=True)
            (pool/"held.json").write_text('{"id":"held"}')
            log=temp/"calls"
            log.touch()
            child=dict(PATH=scratch,HOME=str(temp),TMPDIR=str(temp),DEVICE_CASE=case,
                       EXACT_SHOW_SIMULATOR="0",INVENTORY=str(inventory),RUNTIME_ID=pin[0][2],DEVICE_TYPE=pin[1][2])
            if case=="borrowed": child["EXACT_TEST_BOOTED_SIMULATOR"]="held"
            answer=subprocess.run([str(exe)],env=child,check=True,timeout=30,capture_output=True,text=True)
            calls=log.read_text().replace(str(tree),"$TREE")
            results[case]=dict(answer=answer.stdout.strip(),calls=list(map(json.loads,calls.splitlines())))
    return results
