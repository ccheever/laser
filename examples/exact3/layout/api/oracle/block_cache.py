"""Use the block owner's existing prepared-core table in a separate consumer."""
from pathlib import Path
import hashlib
import json
import shutil

from laser_tests import laser_test
from run import API, OUT, build, run, verify
from seams import inline_cache


def check():
    block=API.parent/"block"
    folder=OUT/"prepared"
    folder.mkdir(exist_ok=True)
    shutil.copyfile(block/"shared.lsrk",folder/"shared.lsrk")
    source=folder/"prepared.lsrk"
    files=[block/"shaping/cache.lsrk",Path("shared.lsrk")]
    test=Path("oracle/storage/inline_cache_tests.lsrk").read_text()
    source.write_text("\n".join([*(p.read_text() for p in files),inline_cache(),test]))
    report=laser_test(source)
    assert report["passed"]==1 and not report["fuel_exhausted"]
    result={target:verify(source,target) for target in ["native64","wasm32"]}
    wasm=folder/"prepared.wasm"
    build(source,"wasm32",["-o",wasm])
    run("node","oracle/storage/inline_cache.mjs",wasm)
    result["arms"]=report["arms"]
    result["sha256"]=hashlib.sha256(source.read_bytes()).hexdigest()
    result["fields_sha256"]=hashlib.sha256((folder/"shared.lsrk").read_bytes()).hexdigest()
    return result


if __name__=="__main__":
    print(json.dumps(check()))
