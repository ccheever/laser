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

def compile_errors(log):
    # Cargo may interleave unrelated warnings. Capture only the primary
    # code, message and location of each compiler diagnostic.
    errors=re.findall(r'^error\[(E\d+)\]: ([^\n]+)\n\s*--> ([^\n]+)',log,re.M)
    assert len(errors)==len(re.findall(r'^error\[',log,re.M)),log[-1000:]
    assert all(path.startswith(('apple/images/src/input_order_tests.rs:', 'apple/images/src/navigation_tests.rs:')) for _,_,path in errors),errors
    assert len(re.findall(r'^error:',log,re.M))==1 and 'could not compile `exact-apple-images` (lib test)' in log
    return sorted(errors)

def failed_cases(log):
    cases=sorted(re.findall(r'^test (\S+) \.\.\. FAILED$',log,re.M))
    assert len(cases)==summary(log)['failed']
    return cases

def stock_parity(stage,adapted,stock):
    assert stage['exit']==stage['stock-suite']['exit']==101
    errors=compile_errors(stock)
    assert errors and compile_errors(adapted)==errors
    assert stage['image-consumer']['exit']==0 and stage['image-consumer']['combined']['passed']>0
    inputs=stage['inputs']
    assert inputs['combined']['passed']>=stage['focused']['passed']
    assert inputs['exit']==stage['stock-contract']['exit']==101
    reference=stage['stock-contract']['failed_tests']
    assert reference and reference==inputs['failed_tests']
    assert inputs['combined']['failed']==len(reference)
    return dict(compiler_errors=errors,failed_tests=reference)
