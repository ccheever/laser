from adapter.integrate import prepare
from observe import BASE,measure,observe
import geo_gate
from groups import source
from workspace import suite

def adapt(src):
    measure.adapt(src)
    import start,lines
    start.adapt(src,measure.item.replace)
    lines.adapt(src,measure.item.replace)
    import placement
    placement.adapt(src,measure.item.replace)
    import finish
    finish.adapt(src,measure.item.replace)
    (src/"resume.rs").write_text("\n".join((BASE/f"adapter/{name}.rs").read_text() for name in ("resume","resume_wire")))

def library():
    return geo_gate.library(source("layout")[len(geo_gate.source()):],"layoutabi")

def integration():
    work,env=prepare("geolayoutint","layoutabi")
    adapt(work/"layout/flex/src")
    return [suite(work,env=env),suite(work,release=False,env=env),suite(work,"exact-layout-block",env=env)]

if __name__=="__main__":
    from groups import gate
    from seeds import SEEDS
    gate("layout",library,observe,6,integration,SEEDS)
