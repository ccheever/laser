from workspace import HERE,OUT,mirror,run,settle,suite
from groups import gate
from geo import project
import hashlib
import shutil
from adapter.integrate import prepare
from importlib import util
import sys,geo_gate
from pathlib import Path
from groups import source
def load(name):
    folder=HERE/name/"oracle"
    sys.path.append(str(folder))
    spec=util.spec_from_file_location(name+"_check",folder/"check.py")
    mod=util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod
layout=load("layout")
simple=load("simple")
def adapt(src):
    layout.adapt(src)
    simple.install(src,True)
    p=src.parents[1]/"api/src/scroll.rs"
    assert p.resolve().is_relative_to(src.resolve().parents[1])
    view=(HERE/"layout/oracle/adapter/scroll_view.rs").read_text()
    data=p.read_text()
    assert data.count(view)==2
    p.write_text(data.replace(view,"",1))

BASE=HERE/"frame/oracle"

def install(src,linked):
    if linked:adapt(src)
    import lifecycle
    lifecycle.wire(src,linked,BASE)
    # The layout job rejects a sideways offer before creating a
    # solver. Use the published K API rule for that preflight.
    from rules import change
    job=src.parents[1]/"api/src/job.rs"
    assert job.resolve().is_relative_to(src.resolve().parents[1])
    body=job.read_text()
    if linked:
        # job.rs calls flex_k directly. Cargo tracks the --extern path
        # but may reuse an API crate linked to an older archive there.
        digest=hashlib.sha256()
        for target in ("native","wasm"):
            binding=OUT/(src.parents[2].name+"-"+target)/"libflex_k.rlib"
            digest.update(binding.read_bytes())
        body+="\n// flex_k bindings "+digest.hexdigest()+"\n"
        guard="if (if q.solver==Solver::Flex{flex_k::fx_f_unsupported(writing.mode as u32).unwrap()}else{writing.mode.is_unsupported()}) {"
    else:
        guard="""#[cfg(not(target_arch="wasm32"))]
        if q.solver==Solver::Flex{
            f_trace::save(&[15,1,1,writing.mode as u64,writing.mode.is_unsupported() as u64]);
        }
        if writing.mode.is_unsupported() {"""
        body+='\n#[cfg(not(target_arch="wasm32"))] mod f_trace {\n'+(HERE/"oracle/trace.rs").read_text()+"\n}\n"
    job.write_text(change(body,"if writing.mode.is_unsupported() {",guard))
    example=src.parent/"examples/share_edges.rs"
    assert example.resolve().is_relative_to(src.parent.resolve())
    body=example.read_text()
    if linked:
        example.write_text(body[:body.index("fn length(")]+(BASE/"adapter/example.rs").read_text())
    else:
        import edges
        edges.observe(src,BASE,example,body)

def observe():
    work=mirror("geoframeref")
    project(work)
    src=work/"layout/flex/src"
    install(src,False)
    shutil.copyfile(HERE/"oracle/trace.rs",src/"trace.rs")
    with (src/"lib.rs").open("a") as f:f.write("\nmod trace;\n")
    raw=OUT/"frame.tsv"
    raw.write_text("")
    return suite(work,env={"FX_TRACE":str(raw)})

def library(dest="frameabi"):
    return geo_gate.library(source("frame")[len(geo_gate.source()):],dest)

def integration():
    work,env=prepare("geoframeint","frameabi")
    install(work/"layout/flex/src",True)
    suites=[suite(work,env=env),suite(work,release=False,env=env),suite(work,"exact-layout-block",env=env)]
    from corpus import compare
    suites[1]["corpus"]=compare(work,env)
    return suites

def grammar():
    import json
    from workspace import RUST
    from adapter.integrate import binding
    root=OUT/"frame-grammar"
    flags=binding(root,source=OUT/"frameabi")
    program=root/"fields.rs"
    program.write_text((BASE/"parser.rs").read_text()+(BASE/"generator.rs").read_text())
    run("rustc","--edition=2021","-Copt-level=3",*flags.split(),program,"-o",root/"fields",cwd=RUST)
    data=json.loads(run(root/"fields",log="frame-grammar.log").stdout)
    print("frame grammar",data)
    return dict(seed="cdd031ab",outcomes=["refused","end_row","next_item","end_table"],header=data[0],item=data[1])

def checked():
    result=library()
    result["grammar"]=grammar()
    return result

if __name__=="__main__":
    from seeds import SEEDS
    gate("frame",checked,observe,2,integration,SEEDS)
