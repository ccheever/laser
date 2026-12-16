"""Try only the affected Wasm assertions. A build or driver failure earns no credit."""
import hashlib,re,subprocess
from pathlib import Path

def fast(work,laser,run,evidence,mutant,tests):
    names=re.findall(r'(?m)^pub fn (test_at_\w+)\(',tests)
    assert names
    module=mutant+'\n'+tests.replace('pub fn test_','@export_abi\npub fn test_')
    (work/'bad.lsrk').write_text(module)
    run([laser,'build','bad.lsrk','--target=wasm32','--release','--lean','-o','bad.wasm'])
    driver=Path('oracle/wasm.js')
    result=subprocess.run(['node',driver.resolve(),'bad.wasm',str(len(names))],cwd=work,
                          text=True,capture_output=True,timeout=120)
    evidence['commands'].append([f'node {driver} bad.wasm {len(names)}',result.returncode])
    evidence.setdefault('fault_modules',[]).append(hashlib.sha256(module.encode()).hexdigest())
    if not result.returncode:
        return False
    failed=re.search(r'^Error: laser_(test_at_\w+) status=\d+ value=\d+$',result.stderr,re.M)
    assert failed and failed[1] in names,result.stderr[-1000:]
    evidence.setdefault('fault_tests',[]).append([failed[1]])
    return True
