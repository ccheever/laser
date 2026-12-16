"""Re-run the committed differential vectors on the current K sources."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys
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
    code = Path("dispatch.lsrk").read_text()+Path("main.lsrk").read_text()+Path("win32.lsrk").read_text()
    names = re.findall(r"(?m)^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)",code)
    assert len(names)==len(set(names)), "duplicate K declaration"
    return code


def platform_cases():
    fields = "msg wp lp bits answer calls kind a b c attached".split()
    tests = [Path("oracle/platform.lsrk").read_text()]
    for i, vector in enumerate(Path("oracle/platform.txt").read_text().splitlines()):
        values = vector.split()
        assert len(values)==len(fields)
        args = ", ".join(k+": "+v for k,v in zip(fields,values))
        tests.append(f"@export_abi\npub fn test_win32_event_{i}() -> bool:\n\treturn win32_case({args})\n")
    return "\n".join(tests)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as d:
        path = Path(d)/"cases.lsrk"
        if sys.argv[1:] == ["win32"]:
            tests=platform_cases()
            names=re.findall(r"(?m)^pub fn (test_win32_\w+)\(",tests)
            assert names
            code=joined()+tests+"\n@export_abi\npub fn cases() -> u32:\n\tfacets no_gc, fuel\n"
            for i,name in enumerate(names,1):
                code+=f"\tif not {name}(): return {i}\n"
            path.write_text(code+"\treturn 0\n")
            result=subprocess.check_output([os.environ["LASER"],"run",path,"--entry","cases"],text=True)
            if result.strip()!="0":
                raise SystemExit("Failed replay at ordinal "+result)
        else:
            vectors = Path("oracle/vectors.txt").read_text().splitlines()
            samples = json.loads(Path("oracle/startup.json").read_text())
            path.write_text(joined()+suite(vectors,samples)+platform_cases())
            subprocess.run([os.environ["LASER"],"test",path],check=True)
