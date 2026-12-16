"""Reproduce the missed selection guards separately from the frozen sweep."""
import json
from pathlib import Path

GUARD="t.len<SES_FIRST or t[4]!=door.rule or door.rule==0"
MISSED=[("or","and"),(GUARD,"false")]


def selection(laser,dest,source,run,complete):
    test=Path("oracle/regressions/selection.lsrk").read_text()
    suite=dest/"stale.lsrk"
    suite.write_text(source+"\n"+test)
    stats=complete(json.loads(run(laser,"test",suite,"--json").stdout),suite)
    assert stats["ok"] and stats["passed"]==1 and set(stats["arms"])=={
        "native-o3","native-asan-ubsan","pilot"}
    def execute(path):
        wasm=path.with_suffix(".wasm")
        run(laser,"build",path,"--lean","--release","--target=wasm32","-o",wasm)
        return run("node","oracle/wasm.js",wasm,expect=False)
    clean=execute(suite)
    assert clean.returncode==0 and int(clean.stdout)==1
    assert source.count(GUARD)==1
    failures=[]
    for i,(old,new) in enumerate(MISSED):
        path=dest/f"stale_{i}.lsrk"
        path.write_text(source.replace(GUARD,GUARD.replace(old,new,1))+"\n"+test)
        result=execute(path)
        assert result.returncode and "Error: laser_test_ses_stale_selection status 0 value 0" in result.stderr,result.stderr
        failures.append([old,new])
    return dict(test="test_ses_stale_selection",arms=stats["arms"],wasm=1,rejected=failures)
