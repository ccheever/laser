"""A missing stop used to spin inside the native mutation run."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
sys.path.append(str(Path(__file__).resolve().parents[2]/"oracle"))
from replay_result import complete
from seeded import probes
from stage import stage


with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as td:
    dest=Path(td)
    test=dest/"truncated.lsrk"
    source=stage(dest)
    old="if high==0: break"
    assert source.count(old)==1
    sample="\n".join(probes("settlement"))
    seen=[]
    for changed in [False,True]:
        body=source.replace(old,"if false: break") if changed else source
        test.write_text(body+"\n"+sample)
        p=subprocess.run([os.environ["LASER"],"test",test,"--json"],text=True,capture_output=True)
        data=complete(json.loads(p.stdout),test)
        assert p.returncode==int(changed) and data["ok"]!=changed
        assert data["passed"]+data["failed"]==sample.count("pub fn test_")
        seen.extend(item["name"] for item in data["entries"][0]["tests"] if item["status"]=="failed")
    assert any("test_ses_cli_work_" in name for name in seen),seen
    print("Refused omission of truncation stop",seen)
    record=dict(compiler=os.environ["K_PIN"],source=hashlib.sha256(source.encode()).hexdigest(),
                sample=hashlib.sha256(sample.encode()).hexdigest(),failures=seen)
    Path("oracle/history/truncation.json").write_text(json.dumps(record,indent=2)+"\n")
