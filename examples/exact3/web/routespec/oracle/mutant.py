"""Re-use the lead's joined dependency graph, changing just the seeded body."""
from pathlib import Path
import os, re, subprocess, sys
root=Path(os.environ['ROUTESPEC_ROOT'])
joined=Path(os.environ['ROUTESPEC_LIB'])
name=sys.argv[1]
def chunk(path):
    body='\n'.join(l for l in path.read_text().splitlines() if not l.startswith('from "'))
    return re.sub(r'^\t+',lambda m:'  '*len(m[0]),body,flags=re.M)
before=chunk(root/name)
after=chunk(Path(name))
src=(joined/'vectors.lsrk').read_text()
assert src.count(before)==1, name
if before==after:
    assert (root/name).read_bytes()==Path(name).read_bytes()
    target=joined/'vectors.wasm'
else:
    target=joined/'mutant.wasm'
    program=joined/'mutant.lsrk'
    program.write_text(src.replace(before,after))
    subprocess.run([os.environ['LASER'],'build',program,'--release','--lean','--target=wasm32','-o',target],check=True)
subprocess.run(['node',root/'oracle/wasm.mjs',target,str(src.count('pub fn test_web_routespec_'))],check=True)
