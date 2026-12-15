"""Re-run the committed differential vectors on the current K sources."""
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile

from startup import startup_cases


def suite(vectors, samples):
    tests = [Path("oracle/replay.lsrk").read_text(), *startup_cases(samples)]
    fields = "event a b w h stale visible shows result_code x y".split()
    for i, vector in enumerate(vectors):
        values = vector.split()
        assert len(values)==len(fields)
        args = ", ".join(k+": "+v for k,v in zip(fields,values))
        tests.append(f"@export_abi\npub fn test_win_{i}() -> bool:\n\treturn win_case({args})\n")
    return "\n".join(tests)


def joined():
    code = Path("dispatch.lsrk").read_text()+Path("main.lsrk").read_text()
    names = re.findall(r"(?m)^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)",code)
    assert len(names)==len(set(names)), "duplicate K declaration"
    return code


if __name__ == "__main__":
    vectors = Path("oracle/vectors.txt").read_text().splitlines()
    samples = json.loads(Path("oracle/startup.json").read_text())
    with tempfile.TemporaryDirectory() as d:
        path = Path(d)/"cases.lsrk"
        path.write_text(joined()+suite(vectors,samples))
        subprocess.run([os.environ["LASER"],"test",path],check=True)
