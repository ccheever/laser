from adapter.integrate import prepare
import geo_gate
from groups import source
from measure import adapt,observe
from workspace import suite

def library():
    return geo_gate.library(source("measure")[len(geo_gate.source()):],"measureabi")

def integration():
    work,env=prepare("geomeasureint","measureabi")
    adapt(work/"layout/flex/src")
    return [suite(work,env=env),suite(work,release=False,env=env),suite(work,"exact-layout-block",env=env)]

if __name__=="__main__":
    from groups import gate
    from seeds import SEEDS
    gate("measure",library,observe,2,integration,SEEDS)
