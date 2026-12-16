"""Probe precondition errors that valid playback inputs cannot trigger."""
import json
from test_report import complete, TIMEOUT
import os
from pathlib import Path
import subprocess
import tempfile


def clock_contracts():
    laser=os.environ["LASER"]
    expected={"test_motion_clock_past_end":"clock_compare",
              "test_motion_clock_reversed":"clock_compare",
              "test_motion_clock_empty_advance":"clock_advance"}
    with tempfile.TemporaryDirectory() as folder:
        src=Path(folder)/"contracts.lsrk"
        wasm=src.with_suffix(".wasm")
        src.write_text(Path("shared/clock_rows.lsrk").read_text()+"\n"+
                       Path("oracle/clock_contracts.lsrk").read_text())
        p=subprocess.run([laser,"test",src,*TIMEOUT,"--json"],stdout=subprocess.PIPE,text=True)
        tests=complete(json.loads(p.stdout),src)
        assert p.returncode and not tests["ok"] and tests["failed"]==len(expected),tests
        assert tests["arms"]==["native-o3","native-asan-ubsan","pilot"],tests
        assert {r["test"] for r in tests["failures"]}==expected.keys(),tests
        for failure in tests["failures"]:
            name=failure["test"]
            assert "precondition failed on `"+expected[name]+"`" in failure["pilot"],failure
            for arm in tests["arms"][:2]:
                assert failure[arm]==name+" 4 0",failure
        subprocess.run([laser,"build",src,"--release","--lean","--target=wasm32",
                        "-o",wasm,"--json"],check=True,stdout=subprocess.PIPE)
        names=json.loads(subprocess.check_output(["node","oracle/contracts.mjs",wasm]))
        assert names==sorted(expected),names
        return dict(rejected=names,arms=tests["arms"]+["wasm32"],status=4)


if __name__=="__main__":
    print(json.dumps(clock_contracts()))
