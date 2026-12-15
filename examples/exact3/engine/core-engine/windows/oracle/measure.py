"""Run an optimized scale probe using the stock app definitions and a named K ABI."""
import json
import os
from pathlib import Path
import subprocess
import sys

def measure(tmp, abi):
    prefix=Path(os.environ['RUST_TREE'],'engine/core-engine/src/app.rs').read_text().split('impl<const DATA:',1)[0]
    source=Path('oracle/scale.rs').read_text().replace('use exact_core_engine::{ExactApp, NavSnapshot};',prefix)
    (tmp/'measure.rs').write_text(source)
    args=json.loads((tmp/'link.json').read_text())
    subprocess.run(['rustc','-O','--edition=2021','-Awarnings',tmp/'measure.rs',*args,
                    '-L',abi,'-lstatic=windows','-o',tmp/'measure'],
                   env=dict(os.environ,WINDOW_BINDINGS=str(abi/'windows.rs')),check=True)
    for _ in range(3):
        subprocess.run([tmp/'measure'],check=True)

if __name__=='__main__':
    tmp=Path(os.environ['CE_WINDOWS_TMP'])
    measure(tmp,Path(sys.argv[1]).resolve() if len(sys.argv)>1 else tmp/'abi')
