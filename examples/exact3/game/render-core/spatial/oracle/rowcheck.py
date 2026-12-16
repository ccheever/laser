"""Replay the original chunk vectors using the typed production table."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

import sweep
from test_report import OPTIONS, validate

here = Path(__file__).resolve().parent
root = Path(os.environ.get('RC_SPATIAL_PARENT', here.parents[1]))
laser = os.environ['LASER']


def vectors():
    return [line for line in (here/'vectors.txt').read_text().splitlines()
            if line.startswith('bands ')]


def units(name):
    order = (here.parent/'sources.order').read_text().split()
    return order[:order.index(name)+1]


def code(name):
    import re
    files = units(name)
    body = [ (root/'types.lsrk').read_text(),sweep.pose_math(True),
             (root/'storage/endpoints.lsrk').read_text() ]
    body.extend((here.parent/f).read_text() for f in files)
    return re.sub(r'^from .*','', '\n'.join(body), flags=re.M)


def suite(name):
    body = [code(name),(here/(name[:-5]+'_tests.lsrk')).read_text()]
    if name=='bands.lsrk':
        data=vectors()
        for i in range(0,len(data),16):
            rows=[]
            for line in data[i:i+16]:
                buf=b''.join(int(x).to_bytes(4,'little') for x in line.split()[2:])
                literal=''.join('\\x%02x'%x for x in buf)
                rows.append('\tif not rc_row_case(b"'+literal+'"): return false')
            body.append(f'\npub fn test_rc_compacted_{i}() -> bool:\n\tfacets no_gc, fuel\n'
                         +'\n'.join(rows)+'\n\treturn true')
    return '\n'.join(body)+'\n'


def run(name,mode):
    work=Path(tempfile.mkdtemp(dir=os.environ['TMPDIR'],prefix='spatial_rows.'))
    if mode=='check': print('Rows in',work,flush=True)
    (work/'tests.lsrk').write_text(suite(name))
    env=dict(os.environ,TMPDIR=str(work))
    def call(*args):
        return subprocess.check_output(args,cwd=work,text=True,env=env,timeout=60 if args[0]=='node' else None)
    if mode!='fast':
        count=validate(call(laser,'test','tests.lsrk',*OPTIONS),'tests.lsrk')
    if mode!='native':
        call(laser,'build','tests.lsrk','--release','--lean','--target=wasm32','-o','tests.wasm')
        wasm=int(call('node',root/'oracle/schedule/wasm.js'))
        if mode=='check':
            assert wasm==count
            return dict(native=count,wasm=wasm,arms=3,
                        replayed_bands=len(vectors()) if name=='bands.lsrk' else 0)


if __name__=='__main__':
    if sys.argv[1]=='check':
        runs={name:run(name,'check') for name in sys.argv[2:]}
        p=Path('evidence.json')
        data=json.loads(p.read_text())
        data['rungs']['2']['typed_tables']=runs
        p.write_text(json.dumps(data,indent=2)+'\n')
    else:
        run(sys.argv[2],sys.argv[1])
