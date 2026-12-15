"""Compile the real sibling modules on all test arms and execute the Wasm ABI."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import subprocess
import sys
import tempfile

from sdk import sdk

root = Path.cwd()
env = dict(os.environ)
if sys.platform == 'darwin':
    env['SDKROOT'] = env.get('XTC_SDK') or str(sdk())
compiler = env['LASER']
meta = dict(compiler=env.get('K_PIN') or env['LASER_PIN'], rust=env['EXACT3_PIN'],
            host=platform.platform(), modules={}, commands=[], passed=False)


def run(*args):
    result = subprocess.run(args, cwd=work, env=env, text=True, capture_output=True)
    meta['commands'].append(dict(command=shlex.join(args).replace(compiler, '$LASER'),
                                 exit=result.returncode))
    output = result.stdout + result.stderr
    if result.returncode:
        raise RuntimeError(output[-1800:])
    return output


with tempfile.TemporaryDirectory() as tmp:
    work = Path(tmp)
    for p in sorted((root/'shared').glob('*.lsrk')):
        shutil.copyfile(p, work/p.name)
        meta['modules'][p.name] = hashlib.sha256(p.read_bytes()).hexdigest()
    try:
        meta['rustc'] = run('rustc', '--version').strip()
        run(compiler, 'verify', 'probe.lsrk', '--lean')
        result = run(compiler, 'test', 'probe.lsrk')
        tests, total = map(int, re.search(r'(\d+)/(\d+) passed', result).groups())
        assert tests == total and tests > 0, result
        meta['three_arm'] = tests
        build = run(compiler, 'build', 'probe.lsrk', '--target=wasm32', '--release',
                    '--lean', '-o', 'probe.wasm')
        js = """const m = new WebAssembly.Instance(new WebAssembly.Module(require('fs').readFileSync('probe.wasm'))).exports
m.memory.grow(1)
const p = m.__heap_base.value
const v = new DataView(m.memory.buffer)
v.setUint32(p, 0xffffffff, true)
if (m.laser_xtc_shared_probe(p) !== 0 || v.getUint32(p, true) !== 0) throw Error('shared check failed')
let refused = 0
for (const op of [0,1,2,3]) {
  if (m.laser_xtc_lease_contract(op,1,1,p) !== 0 || v.getUint32(p,true)!==(op===1?2:1)) throw Error('valid control '+op)
  for (const [slot,role] of (op===0?[[0,1]]:[[0,1],[1,0]])) {
    v.setUint32(p,0xdeadbeef,true)
    const status = m.laser_xtc_lease_contract(op,slot,role,p)
    if (!status || v.getUint32(p,true)!==0xdeadbeef) throw Error('contract '+[op,slot,role,status])
    refused++
  }
}
console.log(refused)
"""
        (work/'probe.js').write_text(js)
        meta['contract_refusals'] = int(run('node', 'probe.js'))
        assert meta['contract_refusals'] == 7
        meta.update(wasm32=True, passed=True)
        print('Shared records:', tests, 'three-arm tests and Wasm passed')
    finally:
        if '--mutate' not in sys.argv:
            (root/'shared/evidence.json').write_text(json.dumps(meta, indent=2)+'\n')
