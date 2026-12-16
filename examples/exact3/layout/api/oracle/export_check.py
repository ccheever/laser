"""Compile one public sibling with the same record closure as its clients."""
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

from imports import consumer, modules
from laser_tests import laser_test

def stage(folder, name):
    private,fields,_=modules(Path("shared.lsrk").read_text())
    (folder/"exchange.lsrk").write_text(fields)
    seen=set()
    def copy_dependencies(src):
        for file in re.findall(r'^from "(\w+\.lsrk)" import ',src,re.M):
            if file=="exchange.lsrk" or file in seen:
                continue
            seen.add(file)
            code=(Path("shared")/file).read_text()
            (folder/file).write_text(code)
            copy_dependencies(code)
    tests=Path(f"shared/{name}_tests.lsrk").read_text()
    copy_dependencies(tests)
    assert name+".lsrk" in seen
    names=re.findall(r"^pub fn (test_la_\w+)\(\) -> bool:",tests,re.M)
    assert names
    probe="pub fn la_export_probe() -> u32:\n\tfacets fuel\n"
    probe+="".join(f"\tif not {test}(): return 0\n" for test in names)
    probe+="\treturn 1\n"
    source=tests+"\n"+private+Path("tree/storage.lsrk").read_text()+"\n"+probe
    path=folder/"published.lsrk"
    path.write_text(consumer(source,fields,module="exchange.lsrk"))
    return path

if __name__=="__main__":
    with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as d:
        path=stage(Path(d),sys.argv[1])
        if sys.argv[2:]==["--fast"]:
            result=subprocess.check_output([os.environ["LASER"],"run",path,"--entry","la_export_probe"],text=True)
            assert result.strip()=="1",result
        else:
            assert len(sys.argv)==2
            print(laser_test(path)["passed"],"tests passed")
