import re, shutil,sys
from workspace import HERE,OUT,suite,mirror
from geo import project
from adapter.integrate import prepare
import geo_gate,groups
sys.path.append(str(HERE/"item/oracle"))
from harness import project_geometry
import compact
BASE=HERE/"support/oracle"
def replace(body,name,code,ordinal=0):
    m=list(re.finditer(r'(?m)^( *)(?:pub(?:\(\w+\))? )?fn '+name+r'\(',body))[ordinal]
    start=body.index("{",m.end())
    end=body.index("\n"+m[1]+"}",start)
    return body[:start+1]+"\n"+code+body[end:]

def install(src,linked):
    project_geometry(src)
    path=src/"simple_inline/support.rs"
    edit=replace if linked else None
    body=compact.wire(path.read_text(),edit)
    import probes
    body=probes.wire(body,edit,BASE)
    import leaf
    body=leaf.wire(body,edit,BASE)
    import loans
    body=loans.wire(body,edit,BASE)
    import scan
    body=scan.wire(body,edit)+"\n"+(BASE/"adapter/scan.rs").read_text()
    if linked:body+="\n"+(BASE/"adapter/visitor.rs").read_text()
    import slots
    body=slots.wire(src,body,edit,BASE)
    import freeze
    body=freeze.wire(body,edit)+"\n"+(BASE/"adapter/freeze.rs").read_text()
    import admission
    absolute=path.with_name("abs.rs")
    body,ab=admission.wire(body,absolute.read_text(),edit)
    import absolute as position
    absolute.write_text(position.wire(src,ab,edit,BASE))
    body=body.replace("\nfn unpack_space(","\npub(super) fn unpack_space(").replace("\nfn space_words(","\npub(super) fn space_words(")
    body+="\n"+(BASE/"adapter/admit.rs").read_text()
    body+="\n"+(BASE/"adapter/words.rs").read_text()
    if not linked:
        body+="\n"+(BASE/"records.rs").read_text()+"\n"+(BASE/"samples.rs").read_text()
    path.write_text(body)

def observe():
    work=mirror("geosupportref")
    project(work)
    src=work/"layout/flex/src"
    install(src,False)
    shutil.copyfile(HERE/"oracle/trace.rs",src/"trace.rs")
    with (src/"lib.rs").open("a") as f:f.write("\nmod trace;\n")
    raw=OUT/"support.tsv"
    raw.write_text("")
    return suite(work,env={"FX_TRACE":str(raw)})

def library(dest="supportabi"):
    return geo_gate.library(groups.source("support")[len(geo_gate.source()):],dest)

def integration():
    work,env=prepare("geosupportint","supportabi")
    install(work/"layout/flex/src",True)
    return [suite(work,env=env),suite(work,release=False,env=env),suite(work,"exact-layout-block",env=env)]

if __name__=="__main__":
    from seeds import SEEDS
    groups.gate("support",library,observe,10,integration,SEEDS)
