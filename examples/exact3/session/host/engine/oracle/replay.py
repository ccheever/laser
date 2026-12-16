"""Replay the checked-in Rust oracle in kmutate's isolated source copy."""
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile

def joined(root=Path(".")):
    def source(name):
        text = (root/name).read_text()
        # The published SHA file uses two spaces per level. Normalize
        # only the temporary join, after checking the original bytes.
        text = re.sub(r"(?m)^(?:  )+", lambda m: "\t"*(len(m[0])//2), text)
        return re.sub(r"(?m)^from .*\n", "", text)+"\n"
    return "".join(source(name) for name in (root/"order").read_text().splitlines())

def checked_report(source, output, count, *, mutant=False):
    report=json.loads(output)
    assert report["test_report_version"]==2 and report["entry_errors"]==0
    entry,=report["entries"]
    assert Path(entry["path"])==source and entry["status"]=="complete" and entry["error"] is None
    tests=entry["tests"]
    assert len(tests)==len({t["name"] for t in tests})==count>0
    for status in ("passed","failed"):
        assert report[status]==sum(t["status"]==status for t in tests)
    assert report["passed"]+report["failed"]==count
    assert report["ok"] is (not mutant) and (report["failed"]>0)==mutant
    assert set(report["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    return report

def test_command(laser, source):
    return [laser,"test",source,"--json","--native-timeout-ms","3600000"]


def focused(raw, tests, module):
    """Keep the tests that can reach a declaration from the mutated file."""
    decl = r"(?m)^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)"
    used = set(re.findall(decl, Path(module).read_text()))
    chunks = re.split(r"(?m)(?=^(?:pub )?fn \w+\()", raw+"\n"+tests)
    refs = {}
    for chunk in chunks:
        match = re.match(decl, chunk)
        if match:
            refs[match[1]] = set(re.findall(r"\b\w+\b", chunk))
    while True:
        added = {n for n, names in refs.items() if names & used} - used
        if not added:
            break
        used |= added
    names = [name for name in re.findall(decl, tests) if name.startswith("test_") and name in used]
    assert names, module
    driver = "\npub fn fast() -> u32:\n" + "".join(
        f"\tif not {name}(): return {i}\n" for i,name in enumerate(names,1))
    return raw + tests + driver + "\treturn 0\n", names


def fast_run(source, raw, tests, module):
    program, names = focused(raw, tests, module)
    source.write_text(program)
    p = subprocess.run([os.environ["LASER"],"run",source,"--entry","fast"],
                       capture_output=True, text=True)
    if p.returncode or not p.stdout.strip().isdigit():
        raise RuntimeError((p.returncode,p.stdout[-500:],p.stderr[-500:]))
    result = int(p.stdout)
    assert 0 <= result <= len(names)
    return names[result-1] if result else None


if __name__=="__main__":
    import sys
    raw=joined()
    tests=Path("oracle/vectors.lsrk").read_text()+"\n"+Path("oracle/private.lsrk").read_text()
    with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as work:
        source=Path(work)/"cases.lsrk"
        if sys.argv[1:2]==["--fast"]:
            failure = fast_run(source, raw, tests, sys.argv[2])
            if failure:
                sys.exit(failure)
        else:
            assert len(sys.argv)==1
            source.write_text(raw+tests)
            output=subprocess.check_output(test_command(os.environ["LASER"],source),text=True)
            passed=checked_report(source,output,tests.count("pub fn test_"))
            print(passed["passed"], "cases")
