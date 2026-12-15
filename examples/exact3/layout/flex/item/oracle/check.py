"""Run from the flex root with the common oracle on PYTHONPATH."""
import sys
import geo_gate
from groups import source
from workspace import suite
from adapter.integrate import prepare
from harness import adapt

def library():
    return geo_gate.library(source("item")[len(geo_gate.source()):],"itemabi")


def integration():
    work,env=prepare("geoitemint","itemabi")
    adapt(work/"layout/flex/src")
    return [suite(work,env=env),suite(work,release=False,env=env),suite(work,"exact-layout-block",env=env)]

if __name__=="__main__":
    from groups import gate
    from harness import observe
    from seeds import SEEDS
    gate("item",library,observe,7,integration,SEEDS)
