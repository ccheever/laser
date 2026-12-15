import geo_gate
from groups import source
from adapter.integrate import prepare
from workspace import suite
from probe import adapt,observe


def library():
    return geo_gate.library(source("fast")[len(geo_gate.source()):],"fastabi")


def integration():
    work,env=prepare("geofastint","fastabi")
    adapt(work/"layout/flex/src")
    return [suite(work,env=env),suite(work,release=False,env=env),suite(work,"exact-layout-block",env=env)]


def check_cases():
    import re
    from workspace import FLEX,OUT
    result=observe()
    tests=(FLEX/"tests/fast_path_equal.rs").read_text()
    names=set(re.findall(r"#\[test\]\s*(?:#\[.*?\]\s*)*fn (\w+)",tests))
    with (OUT/"fast.tsv").open() as f:
        threads={line.partition("\t")[0] for line in f}
    assert len(names)==10 and names<=threads,names-threads
    return result

if __name__=="__main__":
    from groups import gate
    from seeds import SEEDS
    gate("fast",library,check_cases,2,integration,SEEDS)
