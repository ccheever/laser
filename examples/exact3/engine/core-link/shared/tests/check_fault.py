"""Run one imported consumer or all consumers in the kmutate copy."""
import os, subprocess, sys
from pathlib import Path
for name in sys.argv[1:] or ['product','boot','check']:
    source=Path(name+'_tests.lsrk')
    count=source.read_text().count('pub fn test_cl_')
    wasm=source.with_suffix('.wasm')
    subprocess.run([os.environ['LASER'],'build',source,'--dev','--force-all-checks','--target=wasm32','-o',wasm],check=True)
    subprocess.run(['node','wasm.js',wasm,str(count),'bounded'],check=True)
