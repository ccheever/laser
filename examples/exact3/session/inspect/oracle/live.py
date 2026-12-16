"""Exercise both directions on the original interface test's two-use fixture."""
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile


def exercise(exe,tree,scratch,perturbed=False):
    src=(tree/"session/tests/interfaces_cli.rs").read_text()
    fixture=src.split("fn shared_lookup_app(app: &Path) {",1)[1].split("\n}",1)[0]
    rows=[]
    with tempfile.TemporaryDirectory(dir=scratch) as tmp:
        for filename,raw,quoted in re.findall(r'app.join\("([^"]+)"\),\s*(?:r#"(.*?)"#|("(?:[^"\\]|\\.)*"))',fixture,re.S):
            Path(tmp,filename).write_text(raw or json.loads(quoted))
        assert len(list(Path(tmp).iterdir()))==3
        def ask(*args,accept=True,contains=None):
            p=subprocess.run([exe,*args,"--json"],cwd=tmp,capture_output=True,text=True)
            if not p.stdout: raise RuntimeError((args,p.stderr))
            data=json.loads(p.stdout)
            assert (data["verdict"]=="pass")==accept,(args,data)
            if contains: assert contains in p.stdout,(args,data)
            rows.append([list(args),data["verdict"]])
            return data["result"]
        try:
            ask("open","/")
            ask("inspect",accept=False,contains="inspection negative control" if perturbed else "no node is selected")
            if perturbed:
                ask("lookup","badge.contract:5",accept=False,contains="is no source place")
                return rows
            lookup=ask("lookup","badge.contract:5")
            assert [n["test_id"] for n in lookup["nodes"]]==["a","b"]
            assert len(set(n["use_id"] for n in lookup["nodes"]))==2
            ask("lookup","app.contract:5:0",accept=False)
            ask("lookup","app.contract:0:1",accept=False)
            b=ask("select","b")["selection"]
            assert b["node"]["use_id"]==lookup["nodes"][1]["use_id"]
            checkpoint=ask("checkpoint")["checkpoint"]
            inspected=ask("inspect")
            assert inspected["file"]=="badge.contract", inspected
            assert inspected["instance"]["line"]==7, inspected
            assert ask("inspect","b")["instance"]==inspected["instance"]
            provenance=ask("provenance","b")["nodes"]
            assert provenance[0]["place"]["file"]=="badge.contract"
            style=ask("style","b","--property","text_color")
            assert style["value"]==ask("style","--property","text_color")["value"]
            assert ask("checkpoint")["checkpoint"]==checkpoint
            ask("deselect")
            ask("inspect",accept=False)
        finally:
            ask("close")
    return rows


if __name__=="__main__":
    import sys
    print(json.dumps(exercise(Path(sys.argv[1]).resolve(),Path(os.environ["RUST_TREE"]),Path(os.environ["TMPDIR"]))))
