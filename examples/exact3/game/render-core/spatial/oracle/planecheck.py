"""Run only the plane guards and Rust clip rows in the fast stage."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile

import rowcheck
from test_report import OPTIONS,validate

here=Path(__file__).parent
work=Path(tempfile.mkdtemp(dir=os.environ['TMPDIR'],prefix='spatial_planes.'))
v=(here/'replay.lsrk').read_text()
parts=[rowcheck.code('planes.lsrk'),v[:v.index('fn rc_same_bounds')],
       v[v.index('fn rc_case_clip'):v.index('pub fn test_rc_spatial_sizes')],
       (here/'plane_tests.lsrk').read_text()]
for i,line in enumerate((here/'vectors.txt').read_text().splitlines()):
    if not line.startswith('clip '): continue
    raw=b''.join(int(x).to_bytes(4,'little') for x in line.split()[2:])
    data=''.join('\\x%02x'%x for x in raw)
    parts.append(f'pub fn test_rc_clip_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn rc_case_clip(b"{data}")')
(work/'tests.lsrk').write_text('\n'.join(parts)+'\n')
laser=os.environ['LASER']
if sys.argv[1]!='fast':
    count=validate(subprocess.check_output([laser,'test','tests.lsrk',*OPTIONS],cwd=work,text=True),'tests.lsrk')
if sys.argv[1]!='native':
    subprocess.run([laser,'build','tests.lsrk','--release','--lean','--target=wasm32','-o','tests.wasm'],
                   cwd=work,check=True,stdout=subprocess.DEVNULL)
    wasm=int(subprocess.check_output(['node',rowcheck.root/'oracle/schedule/wasm.js'],cwd=work))
    if sys.argv[1]=='check':
        assert count==wasm
        import json
        path=Path('evidence.json')
        data=json.loads(path.read_text())
        data['rungs']['2']['plane_regressions']=dict(native=count,arms=3,wasm=wasm)
        path.write_text(json.dumps(data,indent=2)+'\n')
