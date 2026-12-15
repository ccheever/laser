"""Reuse an unchanged campaign with its original compiler, never relabel it."""
from pathlib import Path
import ast, hashlib, json
ROOT=Path(__file__).resolve().parent.parent

def fingerprint(group, stem):
    folder=ROOT/group
    paths=[folder/(stem+".lsrk")]
    if group=="core":
        script=ROOT/"oracle/check.py"
        paths+=[ROOT/"oracle/vectors",ROOT/"shared.lsrk",ROOT/"oracle/profiles.py"]
        paths+=sorted((ROOT/"oracle").glob("*_tests.lsrk"))
    elif group=="workers":
        script=folder/"oracle/check.py"
        if stem in ("cache","messages"):
            paths+=[folder/"messages.lsrk",folder/"cache.lsrk",folder/"oracle/cache-vectors",
                    folder/"oracle/cache_tests.lsrk",folder/"oracle/cache_vectors.py"]
        elif stem in ("thread_join","kept"):
            paths+=[folder/"oracle/traces",folder/("oracle/join_tests.lsrk" if stem=="thread_join" else "oracle/pool_tests.lsrk")]
        else:
            prefix="pipeline" if stem=="pipelines" else stem
            paths+=[folder/"oracle"/(("launch" if stem=="warm" and suffix=="-vectors" else prefix)+suffix) for suffix in ("-vectors","_tests.lsrk","_vectors.py")]
    else:
        script=ROOT/"oracle/group.py"
        paths+=[folder/"oracle/vectors",folder/"oracle/guards.lsrk"]
    code=script.read_text()
    replay=next(f for f in ast.parse(code).body if isinstance(f,ast.FunctionDef) and f.name=="replay")
    h=hashlib.sha256(ast.get_source_segment(code,replay).encode())
    for p in paths:
        h.update(hashlib.sha256(p.read_bytes()).digest())
    return h.hexdigest()

def previous(group,stem):
    old=json.loads((ROOT/"oracle/previous-sweeps.json").read_text())[group+"/"+stem]
    if fingerprint(group,stem)!=old["inputs_sha256"]:return None
    return {**old["results"],"compiler":old["compiler"],"inputs_sha256":old["inputs_sha256"]}
