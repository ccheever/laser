"""Reproduce SDK failures against the same fixtures without either overlay."""
from pathlib import Path
import os,re,json
from contextlib import contextmanager

loader_paths=[Path("loader/src/lib.rs"),Path("loader/src/loaded.rs"),Path("loader/build.rs")]

@contextmanager
def original(it,paths):
    # This loader owner is linked into host allocation tests only. A
    # simulator archive must not embed object files built for macOS.
    paths=[p for p in paths if (it.tree/p).exists()]
    root=Path(os.environ["RUST_TREE"])
    saved={p:(it.tree/p).read_bytes() for p in paths}
    try:
        for p in paths:
            if (root/p).exists(): (it.tree/p).write_bytes((root/p).read_bytes())
            else: (it.tree/p).unlink()
        yield
    finally:
        for p,data in saved.items(): (it.tree/p).write_bytes(data)

def compare(it,cases):
    if not any(r["exit"] for r in cases): return []
    paths=[it.src/"core_product.rs",it.src/"tier2_plan_check.rs",it.tool/"build.rs",*loader_paths]
    results=[]
    with original(it,paths):
        for row,label,opts in zip(cases,["stock-sdk","stock-promotion"],[["--test","compile_products"],["--lib"]],strict=True):
            if row["exit"]:
                assert row["failures"] and len(row["failures"])==row["failed"]
                control=it.suite(label,it.pkg,opts,["--ignored","--exact",*row["failures"]])
                results.append(control)
    return results

def failures(text,work):
    rows={}
    for name,body in re.findall(r"^---- (\S+) stdout ----\n(.*?)(?=^---- \S+ stdout ----|^failures:$|\Z)",text,re.M|re.S):
        def unquote(match):
            try: return json.loads(match[1])
            except ValueError: return match[0]
        body=re.sub(r'^.*?: Internal\((".*")\)$',unquote,body,flags=re.M)
        body=re.sub(r"\x1b\[[0-9;]+m","",body)
        body=body.replace(str(work),"$WORK").replace(str(work.parent),"$TARGET")
        key=[x.strip()[:500] for x in body.splitlines() if re.search(
            r"error\[E\d+\]|: error:|^error:|expected .+found |^Error:|^thread |^ *--> .*captured.rs|^ld:|^fatal error:",x)]
        rows[name]=dict(excerpt=body[:500],diagnostics=key[:16],end=body[-500:] if len(body)>500 else "")
    return rows
