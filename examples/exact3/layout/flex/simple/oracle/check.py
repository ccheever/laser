from pathlib import Path
import importlib.util
import shutil
import sys

from adapter.integrate import prepare
import geo_gate
from geo import project
from groups import source,gate
from workspace import HERE,OUT,mirror,suite

BASE=HERE/"simple/oracle"

def load_patch():
    folder=HERE/"patch/oracle"
    sys.path.append(str(folder))
    spec=importlib.util.spec_from_file_location("inline_patch",folder/"check.py")
    api=importlib.util.module_from_spec(spec)
    spec.loader.exec_module(api)
    return api

patch=load_patch()

def install(src,linked):
    if linked:
        patch.install(src,True)
    else:
        patch.support.project_geometry(src)
        api=src.parents[1]/"api/src/job/cold.rs"
        assert api.resolve().is_relative_to(src.resolve().parents[1])
        with api.open("a") as f:f.write("\n"+(patch.support.BASE/"factory.rs").read_text())
    geo=src/"geometry.rs"
    geo.write_text(geo.read_text().replace("\nfn container_words(","\npub(crate) fn container_words("))
    path=src/"simple_inline.rs"
    body=path.read_text()
    edit=patch.support.replace if linked else None
    import inline_metrics
    body=inline_metrics.wire(body,edit,BASE)
    import inline_gate
    body=inline_gate.wire(body,edit,BASE)
    import inline_items
    body=inline_items.wire(src,body,edit,BASE)
    if not linked:
        body+="\n"+(BASE/"records.rs").read_text()+"\n"+(BASE/"samples.rs").read_text()
    path.write_text(body)

def observe():
    work=mirror("geosimpleref")
    project(work)
    src=work/"layout/flex/src"
    install(src,False)
    shutil.copyfile(HERE/"oracle/trace.rs",src/"trace.rs")
    with (src/"lib.rs").open("a") as f:f.write("\nmod trace;\n")
    raw=OUT/"simple.tsv"
    raw.write_text("")
    return suite(work,env={"FX_TRACE":str(raw)})

def library(dest="simpleabi"):
    return geo_gate.library(source("simple")[len(geo_gate.source()):],dest)

def integration():
    work,env=prepare("geosimpleint","simpleabi")
    install(work/"layout/flex/src", True)
    return [suite(work,env=env),suite(work,release=False,env=env),suite(work,"exact-layout-block",env=env)]

if __name__=="__main__":
    from seeds import SEEDS
    gate("simple",library,observe,5,integration,SEEDS)
