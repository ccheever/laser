from pathlib import Path
import importlib.util
import shutil
import sys

from adapter.integrate import prepare
import geo_gate
from geo import project
from groups import source,gate
from workspace import HERE,OUT,mirror,suite

BASE=HERE/"patch/oracle"

def load_support():
    folder=HERE/"support/oracle"
    sys.path.append(str(folder))
    spec=importlib.util.spec_from_file_location("inline_support",folder/"check.py")
    api=importlib.util.module_from_spec(spec)
    spec.loader.exec_module(api)
    return api

support=load_support()

def install(src,linked):
    if linked:
        support.install(src,True)
    else:
        support.project_geometry(src)
        api=src.parents[1]/"api/src/job/cold.rs"
        assert api.resolve().is_relative_to(src.resolve().parents[1])
        with api.open("a") as f:f.write("\n"+(support.BASE/"factory.rs").read_text()+"\n"+(BASE/"factory.rs").read_text())
    path=src/"simple_inline/patch.rs"
    body=path.read_text()
    import rules
    body=rules.wire(body,support.replace if linked else None,BASE)
    import minimum
    body=minimum.wire(body,support.replace if linked else None,BASE)
    import header
    body=header.wire(body,support.replace if linked else None,BASE,src)
    import line
    body=line.wire(body,support.replace if linked else None,BASE)
    if not linked:
        body+="\n"+(BASE/"records.rs").read_text()+"\n"+(BASE/"samples.rs").read_text()+"\n"+(BASE/"scene.rs").read_text()
    path.write_text(body)

def observe():
    work=mirror("geopatchref")
    project(work)
    src=work/"layout/flex/src"
    install(src,False)
    shutil.copyfile(HERE/"oracle/trace.rs",src/"trace.rs")
    with (src/"lib.rs").open("a") as f:f.write("\nmod trace;\n")
    raw=OUT/"patch.tsv"
    raw.write_text("")
    return suite(work,env={"FX_TRACE":str(raw)})

def library(dest="patchabi"):
    return geo_gate.library(source("patch")[len(geo_gate.source()):],dest)

def integration():
    work,env=prepare("geopatchint","patchabi")
    install(work/"layout/flex/src", True)
    return [suite(work,env=env),suite(work,release=False,env=env),suite(work,"exact-layout-block",env=env)]

if __name__=="__main__":
    from seeds import SEEDS
    gate("patch",library,observe,3,integration,SEEDS)
