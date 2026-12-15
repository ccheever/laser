"""Run from a kmutate copy after ./check.sh has produced the four stock streams."""
import os
from pathlib import Path
import re
import tempfile
import sys

from run import OUT, build, join, run


def audit(typed=False):
    # Reuse only the stock data. Each mutant gets its own source and Wasm module.
    fixtures=Path(os.environ.get("LA_FIXTURES",OUT))
    files=[fixtures/(name+".bin") for name in ["cases","marks","pages","maps"]]
    for path in ([] if typed else files):
        assert path.is_file() and path.stat().st_size>0,path
    tests=Path("core/tests.lsrk").read_text()
    names=re.findall(r"^fn (test_la_\w+)\(\) -> bool:",tests,re.M)
    assert names and len(names)==tests.count("fn test_")
    transport=["oracle/probe.lsrk","oracle/storage/marks.lsrk","oracle/storage/pages.lsrk",
               "oracle/storage/maps.lsrk"]
    src=join(([] if typed else transport)+["core/tests.lsrk"])
    src+="\n@export_abi\nfn la_private_checks() -> u32:\n\tfacets no_gc, fuel\n"
    for i,name in enumerate(names,1):
        src+=f"\tif not {name}(): return {i}\n"
    src+="\treturn 0\n"
    with tempfile.TemporaryDirectory(dir=OUT) as tmp:
        path=Path(tmp)/"audit.lsrk"
        path.write_text(src)
        wasm=path.with_suffix(".wasm")
        build(path,"wasm32",["-o",wasm])
        from storage.typed import fixture
        run("node","oracle/accepted.mjs",wasm,fixture(path.parent),"--private")
        if not typed:
            run("node","oracle/check.mjs",wasm,*files,"--private")


def session_audit():
    # Build from the kmutate copy. Using an earlier combined.lsrk would
    # silently discard the seeded fault in a session service.
    from groups import SESSION, assignments, production
    from projection import projections
    from session import private_names, focused
    paths=[s for g in assignments() if g!="core" for s in production(g)]
    pairs,batches,cases=projections()
    source,tests=focused(join(paths+list(SESSION)),
                         Path("oracle/projection.lsrk").read_text()+"\n"+cases)
    assert pairs and len(tests)==len(private_names())+batches
    assert set(private_names())<=set(tests)
    with tempfile.TemporaryDirectory(dir=OUT) as tmp:
        path=Path(tmp)/"session.lsrk"
        path.write_text(source)
        wasm=path.with_suffix(".wasm")
        build(path,"wasm32",["-o",wasm])
        run("node","oracle/session.mjs",wasm,*tests)


if __name__=="__main__":
    if sys.argv[1:]==["session"]:
        session_audit()
    elif sys.argv[1:]==["typed"]:
        audit(typed=True)
    else:
        assert not sys.argv[1:]
        audit()
