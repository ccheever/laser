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
    import choice
    choice.adapt(src,measure.item.replace)
    import advance
    advance.adapt(src,measure.item.replace)
    import inline
    inline.adapt(src,measure.item.replace)
    import cold
    cold.adapt(src,measure.item.replace)
    import position
    position.adapt(src,measure.item.replace)
    import positioned
    positioned.adapt(src,measure.item.replace)
    (src/"resume.rs").write_text("\n".join((BASE/f"adapter/{name}.rs").read_text() for name in ("resume","resume_wire")))
    import dispatch
    dispatch.adapt(src,measure.item.replace)
    import order
    order.adapt(src,measure.item.replace)
    import route
    route.adapt(src,measure.item.replace)
    from adapter import targets
    targets.install(src)


def library(dest="layoutabi"):
    return geo_gate.library(source("layout")[len(geo_gate.source()):],dest)

def integration():
    work,env=prepare("geolayoutint","layoutabi")
    adapt(work/"layout/flex/src")
    return [suite(work,env=env),suite(work,release=False,env=env),suite(work,"exact-layout-block",env=env)]

if __name__=="__main__":
    from groups import gate
    from seeds import SEEDS
    gate("layout",library,observe,16,integration,SEEDS)
