"""Compare supplemental public calls and require their native return events."""
from pathlib import Path
import os
import re
from assemble import scratch
from runtime_calls import verify

def check(run, commands, linked, flags):
    folder = Path(__file__).parent
    answers = []
    for root in [scratch/"stock",linked]:
        lib = root/"text/engine/src/lib.rs"
        initial = lib.read_bytes()
        try:
            lib.write_bytes(initial+(folder/"public.rs").read_bytes())
            env = dict(os.environ, **(flags if root==linked else {}))
            log = run("cargo","test","--locked","--offline","-p","exact-text","--lib",
                      "te_itemize_public","--","--nocapture",cwd=root,env=env)
            passed, = re.findall(r"test result: ok\. (\d+) passed",log)
            assert int(passed)==2
            result, = re.findall(r"^PUBLIC (.*)$",log,re.M)
            answers.append(result)
        finally:
            lib.write_bytes(initial)
    assert answers[0]==answers[1]
    expected=set((folder/"supplement.txt").read_text().split())
    observed={p.name for p in (scratch/"called").iterdir()}
    verify(expected,observed)
    for name in expected:
        try:
            verify(expected,observed-{name})
        except RuntimeError:
            continue
        raise AssertionError(name)
    return dict(passed=int(passed),public=answers[0],required=sorted(expected))
