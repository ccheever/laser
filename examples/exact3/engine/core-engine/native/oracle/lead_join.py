"""Exercise the lead's production join without the other independent lanes."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys

def check_join(tmp, laser):
    root=Path.cwd().parent
    sys.path.insert(0, str(root/'oracle'))
    import combined
    groups=['paint','engine','native']
    directory=Path.cwd()
    order=[]
    try:
        os.chdir(root)
        body=combined.assemble([dict(group=g) for g in groups], order)
    finally:
        os.chdir(directory)
        sys.path.pop(0)
    path=tmp/'combined_native.lsrk'
    path.write_text(body)
    flags=['--target=native64','--lean']
    info=json.loads(subprocess.check_output([laser,'verify',path,*flags,'--json']))
    assert info['ok'] and info['lean_certify_ok']
    abi=tmp/'abiall'
    abi.mkdir(exist_ok=True)
    subprocess.run([laser,'build',path,*flags,'--release','--emit-abi',abi,
                    '--static-lib',abi/'libcombined_native.a'],check=True,stdout=subprocess.DEVNULL)
    test=tmp/'combined_test.lsrk'
    test.write_text(body+'\n'+Path('oracle/components.lsrk').read_text())
    text=subprocess.check_output([laser,'test',test],text=True)
    print(text,flush=True)
    passed,total=map(int,re.search(r'(\d+)/(\d+) passed',text).groups())
    assert passed==total>0
    n=info['lean_approved_sites']
    return dict(groups=groups,files=len(order),sha256=hashlib.sha256(body.encode()).hexdigest(),
                approved=n,residual=info['lean_total_sites']-n,
                commands=['laser verify combined_native.lsrk --target=native64 --lean --json',
                          'laser build combined_native.lsrk --target=native64 --lean --release --emit-abi abiall --static-lib abiall/libcombined_native.a',
                          'laser test combined_test.lsrk'],tests=passed)
