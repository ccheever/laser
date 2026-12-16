"""Replay both the stock Swift fixture and generated batches on its observer."""
import os,subprocess,re
from pathlib import Path
from workspace import original,work
from suites import env

path=work/'url'
laser=os.environ['LASER']

def run(cmd):
    return subprocess.check_output(cmd,cwd=path,env=env(),text=True)

def build():
    path.mkdir(exist_ok=True)
    source=Path('oracle/url.lsrk').read_text()
    (path/'url.lsrk').write_text(source)
    args=['build','url.lsrk','--release','--lean','--static-lib','liburl.a','--emit-abi','abi']
    log=subprocess.check_output([laser]+args,cwd=path,text=True,stderr=subprocess.STDOUT)
    match=re.search(r'LEAN (\d+)/(\d+)|(\d+)/(\d+) CheckIr sites approved by Lean',log)
    approved,total=[int(x) for x in match.groups() if x]
    return dict(command='laser '+' '.join(args),approved=approved,residual=total-approved)

def fixed():
    import native_report
    source=(path/'url.lsrk').read_text()
    tests=Path('oracle/url_cases.lsrk').read_text()
    (path/'cases.lsrk').write_text(source+'\n'+tests)
    n=native_report.run(path,os.environ,'cases.lsrk',tests.count('pub fn test_at_'))
    wasm=['build','cases.lsrk','--release','--lean','--target=wasm32','-o','url.wasm']
    run([laser,*wasm])
    wasm_count=int(run(['node',Path('../oracle/wasm.js').resolve(),'url.wasm',str(n)]).split()[0])
    return dict(native=native_report.command('cases.lsrk'),passed=n,
                wasm='laser '+' '.join(wasm),wasm_passed=wasm_count)

def check(count=1_000_000):
    # Swift 6.4.2 aborts while importing the unrelated inline resize
    # implementation. Project just the generated declarations, unchanged.
    header=(path/'abi/laser_rt.h').read_text().splitlines()
    types=[line for line in header if line.endswith((' LaserSliceU8;', ' LaserSliceU32;', ' LaserMutSliceU32;'))]
    api=[line for line in (path/'abi/url.h').read_text().splitlines() if line.startswith('uint32_t laser_at_url_')]
    assert len(types)==len(api)==3
    (path/'loans.h').write_text('#include <stdint.h>\n#include <stdbool.h>\n'+'\n'.join(types+api)+'\n')
    swift=['xcrun','swiftc','-O','-import-objc-header','loans.h','main.swift','-L.','-lurl','-o','observe']
    harness=(original/'apple/tool/tests/OpenURLHarness.swift').read_text()
    port=Path('oracle/URLBridge.swift').read_text()
    (path/'main.swift').write_text(harness+'\n'+port)
    run(swift)
    run(['./observe'])
    # Corrupt the completed C call independently at each extension entry.
    # Ignore a crash or a tool error only by failing the check.
    hooks=[]
    for line in api:
        ret,name,formals=re.match(r'(\w+) (\w+)\((.*)\);',line).groups()
        actuals=[part.split()[-1].strip('*') for part in formals.split(',')]
        hooks.append(f'static inline {ret} probe_{name}({formals}) {{ '
                     f'{ret} status={name}({",".join(actuals)}); '
                     f'if(getenv("{name}")) *out_ret=0; return status; }}\n'
                     )
    (path/'observe.h').write_text('#include <stdlib.h>\n#include "loans.h"\n'+''.join(hooks))
    (path/'main.swift').write_text(harness+'\n'+port.replace('laser_at_url_','probe_laser_at_url_'))
    run(['observe.h' if arg=='loans.h' else arg for arg in swift])
    run(['./observe'])
    refused=[]
    for name in re.findall(r'uint32_t (laser_at_url_\w+)\(', '\n'.join(api)):
        p=subprocess.run(['./observe'],cwd=path,env={**env(),name:'1'},capture_output=True,text=True)
        if p.returncode!=1 or 'FAIL ' not in p.stdout: raise RuntimeError('URL bypass '+name+p.stderr)
        refused.append(name)
    assert len(refused)==len(api)
    stock=(original/'apple/swift/OpenURL.swift').read_text()
    stock=stock.replace('import UIKit','final class Stock {}').replace('extension SessionView','extension Stock')
    (path/'main.swift').write_text(harness[:harness.index('exit(MainActor')]+port+'\n'+stock+
                                  '\n'+Path('oracle/URLInputs.swift').read_text())
    run(swift)
    seen,opens=map(int,run(['./observe',str(count)]).split())
    assert seen==count and 0<opens<seen
    return dict(swift=' '.join(swift),observer='OpenURLHarness.swift',wrong_answers=refused,
                generated_urls=seen,command_batches=seen,opens=opens)
