"""Keep mutation inputs immutable. Only scratch receipts can be refreshed."""
import json,os,shutil
from pathlib import Path
import audit

def verify(work, groups):
    root=work/'sweep'
    oracle=root/'oracle'
    oracle.mkdir(parents=True,exist_ok=True)
    for source in ['fault.py','wasm.js','linker.py']:
        shutil.copy(Path('oracle')/source,oracle)
    for name in groups:
        shutil.copy(name+'.lsrk',root)
        receipt=Path('oracle')/(name+'.audit.json')
        if receipt.exists():
            shutil.copy(receipt,oracle)
    cwd=Path.cwd()
    try:
        os.chdir(root)
        results=audit.audit(work,groups)
        for name in groups:
            path=oracle/(name+'.audit.json')
            data=json.loads(path.read_text())
            data["compiler_pin"]=os.environ['K_PIN']
            path.write_text(json.dumps(data,indent=2)+'\n')
            results[name].update(digest=data['digest'],compiler_pin=data['compiler_pin'],command=data['command'])
        return results
    finally:
        os.chdir(cwd)
