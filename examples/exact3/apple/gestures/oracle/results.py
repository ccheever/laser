"""Keep package outcomes and diagnostics even if a sibling fails to build."""
import re
from native import cargo

def extra_suites():
    cmd=cargo()
    yield "image-consumer",cmd+["--test","gesture_reorder_abi"]
    yield "inputs",["exact-apple-inputs" if x=="exact-apple-images" else x for x in cmd]

def summary(log):
    groups=re.findall(r"test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored",log)
    return dict(zip(("passed","failed","ignored"),[sum(map(int,col)) for col in zip(*groups)]))

def outcome(log,code):
    result=dict(exit=code,combined=summary(log))
    runs=re.split(r"^\s*Running |^\s*Doc-tests ",log,flags=re.M)
    suites=[]
    for run in runs[1:]:
        counts=summary(run)
        if counts: suites.append(dict(name=run.splitlines()[0].split(" (")[0],**counts))
    if suites: result["targets"]=suites
    if code:
        result["diagnostics"]="\n".join(re.findall(
            r"^error[^\n]*|^\s*--> apple/images/src/(?:input_order|navigation)_tests.rs:[^\n]*"
            r"|^test [^\n]*FAILED|^---- [^\n]*|^thread [^\n]*|^Swift has [^\n]*|^[^\n]*ModuleCarrier.swift contains process state[^\n]*",log,re.M))
    return result
