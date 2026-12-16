"""Run only the unchanged failing scroll case with the same short temporary root."""
import hashlib,json,os,re,subprocess,sys
from pathlib import Path
from linked import work,overlay,group

name="appkit_navigation_scroll_keeps_native_range_and_indicator_clearance"
env=overlay.isolated()
env["TMPDIR"]=os.environ["AT_TEST_TMPDIR"]
data=[]
for side in ("linked-after-control","stock"):
    output=(work/(side+".log")).read_text()
    exe=Path(re.search(r"Running tests/navigation_insets.rs \((.+)\)",output)[1])
    args=[str(exe),"--exact",name,"--nocapture","--test-threads=1"]
    run=subprocess.run(args,env=env,cwd=overlay.tree/"host/macos",text=True,capture_output=True)
    log=run.stdout+run.stderr
    assert "running 1 test" in log
    data.append(dict(side=side,binary_sha256=hashlib.sha256(exe.read_bytes()).hexdigest(),
        case=name,exit=run.returncode,k_calls=log.count("K returned"),
        diagnostics=[s for s in log.splitlines() if "Precondition failed" in s or "test result:" in s]))
    print(data[-1],flush=True)
(Path(os.environ["TYPO_OUT"])/"isolation.json").write_text(json.dumps(data,indent=2)+"\n")
assert data[0]["exit"]==data[1]["exit"],"isolated scroll case differs from stock"
