"""Run an editing mutation against the matching stock vectors and boundaries."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
from render import replay
from stage import stage
sys.path.append(str(Path(__file__).resolve().parents[2]/"oracle"))
from replay_result import complete

prefixes={
    "binding": ("instruction","numeric"),
    "capture": ("index","calls","capture"),
    "header": ("header",),
    "compile_range": ("range","mounted"),
    "mounted_site": ("mounted",),
    "structure": ("structure",),
    "before": ("before",),
    "timing": ("timing",),
    "publish": ("publish",),
    "open": ("open",),
    "rank": ("rank",),
    "files": ("files",),
    "walk": ("walk",),
    "preflight": ("preflight",),
    "dispatch": ("dispatch",),
    "publication": ("overlay",),
    "place": ("place","relative"),
    "proof": ("proof",),
    "exclusion": ("exclusion",),
    "style": ("style",),
    "literal": ("bound",),
    "component": ("candidates",),
    "selected_site": ("site",),
    "recorded": ("record_",),
    "removal": ("remove",),
    "locate": ("graph",),
    "restore": ("restore",),
    "css": ("css",),
    "notice": ("notice","held"),
    "argument": ("arg",),
    "spelling": ("arg","spelling"),
    "value": ("format",),
    "apply": ("apply",),
    "static_id": ("exclusion","candidates"),
    "domain": ("domain",),
    "resolved": ("mapped","value"),
    "choice": ("choice",),
    "naming": ("name",),
    "failure": ("compile","input"),
}
with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as d:
    dest=Path(d).resolve()
    subject=sys.argv[1]
    src=stage(dest,"replay",{})
    cases=[]
    for block in re.split(r"(?=^(?:pub )?fn )",replay(),flags=re.M):
        if not block.startswith("pub fn test_") or block.startswith(tuple("pub fn test_ses_edit_"+p for p in prefixes[subject])):
            cases.append(block)
    tests="".join(cases)
    assert tests.count("pub fn test_")>1
    entry="sample.lsrk"
    check=src+"\n"+tests
    if "--fast" in sys.argv:
        from subset import subset
        check=subset(src,tests)
    (dest/entry).write_text(check)
    result=subprocess.run([os.environ["LASER"],"test",entry,"--json"],cwd=d,
                          text=True,capture_output=True,env={**os.environ,"TMPDIR":d})
    try:
        stats=complete(json.loads(result.stdout),entry)
    except (ValueError, KeyError):
        print(result.stdout[:1450],result.stderr[:480])
        raise
    if not stats["ok"]:
        print(str(stats["failures"])[:800])
    assert stats["passed"]==tests.count("pub fn test_") and not stats["fuel_exhausted"]
    assert not result.returncode
