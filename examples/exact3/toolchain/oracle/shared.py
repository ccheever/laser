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
suite = sys.argv[1] if len(sys.argv)>1 and not sys.argv[1].startswith('--') else 'lease'
folder = root/'shared' if suite=='lease' else root/'shared'/suite
sources = list(folder.glob('*.lsrk'))
if suite in ('checkpoint','prepared','commit'):
    sources.append(root/'types.lsrk')
if suite=='paths':
    sources.append(root/'publish/record_path.lsrk')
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
    for p in sorted(sources):
        shutil.copyfile(p, work/p.name)
        meta['modules'][str(p.relative_to(root)) if suite!='lease' else p.name] = hashlib.sha256(p.read_bytes()).hexdigest()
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
"""
        if suite=='lease':
            js += """let refused = 0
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
        if suite=='checkpoint':
            js += """let refused = 0
for (const [op,n,h] of [[0,3,64],[0,5,96],[0,4,63],[0,4,65],[0,4,95],[0,4,97],[1,4,0],[2,3,0]]) {
  v.setUint32(p,0xdeadbeef,true)
  const status=m.laser_xtc_checkpoint_contract(op,n,h,p)
  if (!status || v.getUint32(p,true)!==0xdeadbeef) throw Error('contract '+[op,n,h,status])
  refused++
}
console.log(refused)
"""
        if suite=='prepared':
            js += """let refused = 0
for (const [flags,held,op] of [[8,0,2],[9,0,2],[1,16,2],[1,17,2],[4,1,0],[4,1,1],[4,1,6],[4,1,7]]) {
  v.setUint32(p,0xdeadbeef,true)
  const status=m.laser_xtc_prepared_contract(flags,held,op,p)
  if (!status || v.getUint32(p,true)!==0xdeadbeef) throw Error('contract '+[flags,held,op,status])
  refused++
}
console.log(refused)
"""
        if suite=='commit':
            js += """let refused = 0
for (const [op,n,id] of [[0,69,0],[0,0,0],[1,69,1],[1,70,12],[1,70,13],[2,70,9],[2,70,11],[3,70,14],[3,70,16],[4,70,69]]) {
  v.setUint32(p,0xdeadbeef,true)
  const status=m.laser_xtc_commit_contract(op,n,id,p)
  if (!status || v.getUint32(p,true)!==0xdeadbeef) throw Error('contract '+[op,n,id,status])
  refused++
}
console.log(refused)
"""
        if suite=='sync':
            js += """let refused = 0
for (const [op,site] of [[0,5],[0,6],[1,5],[1,6]]) {
  v.setUint32(p,0xdeadbeef,true)
  const status=m.laser_xtc_sync_contract(op,site,p)
  if (!status || v.getUint32(p,true)!==0xdeadbeef) throw Error('contract '+[op,site,status])
  refused++
}
console.log(refused)
"""
        if suite=='deadline':
            js += """let refused = 0
for (const [op,n] of [[0,1e9],[1,1e9],[2,1e9],[3,1e9],[4,0],[4,1],[4,3]]) {
  v.setUint32(p,0xdeadbeef,true)
  const status=m.laser_xtc_deadline_contract(op,n,p)
  if (!status || v.getUint32(p,true)!==0xdeadbeef) throw Error('contract '+[op,n,status])
  refused++
}
console.log(refused)
"""
        (work/'probe.js').write_text(js)
        output=run('node','probe.js')
        if suite in ('lease','checkpoint','prepared','commit','sync','deadline'):
            meta['contract_refusals'] = int(output)
            assert meta['contract_refusals'] == {'lease':7,'checkpoint':8,'prepared':8,'commit':10,'sync':4,'deadline':7}[suite]
        meta.update(wasm32=True, passed=True)
        print('Shared records:', tests, 'three-arm tests and Wasm passed')
    finally:
        if '--mutate' not in sys.argv:
            (folder/'evidence.json').write_text(json.dumps(meta, indent=2)+'\n')
