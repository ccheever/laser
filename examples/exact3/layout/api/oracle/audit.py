"""Run from a kmutate copy after ./check.sh has produced the four stock streams."""
import os
from pathlib import Path
import re
import tempfile

from run import OUT, build, join, run


def audit():
    # Reuse only the stock data. Each mutant gets its own source and Wasm module.
    fixtures=Path(os.environ.get("LA_FIXTURES",OUT))
    files=[fixtures/(name+".bin") for name in ["cases","marks","pages","maps"]]
    for path in files:
        assert path.is_file() and path.stat().st_size>0,path
    tests=Path("core/tests.lsrk").read_text()
    names=re.findall(r"^fn (test_la_\w+)\(\) -> bool:",tests,re.M)
    assert names and len(names)==tests.count("fn test_")
    src=join(["oracle/probe.lsrk","oracle/storage/marks.lsrk","oracle/storage/pages.lsrk",
              "oracle/storage/maps.lsrk","core/tests.lsrk"])
    src+="\n@export_abi\nfn la_private_checks() -> u32:\n\tfacets no_gc, fuel\n"
    for i,name in enumerate(names,1):
        src+=f"\tif not {name}(): return {i}\n"
    src+="\treturn 0\n"
    with tempfile.TemporaryDirectory(dir=OUT) as tmp:
        path=Path(tmp)/"audit.lsrk"
        path.write_text(src)
        wasm=path.with_suffix(".wasm")
        build(path,"wasm32",["-o",wasm])
        run("node","oracle/check.mjs",wasm,*files,"--private")


if __name__=="__main__":
    audit()
