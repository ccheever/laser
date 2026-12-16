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
if suite in ('checkpoint','index','parent','journal','update','page','prepared','commit','origin','archive','floor','pages','places','signer','verified','staged'):
    sources.append(root/'types.lsrk')
if suite=='complete':
    sources.append(root/'vendor/base/text.lsrk')
if suite=='app':
    sources.extend(root/'vendor/base'/(name+'.lsrk') for name in ('json','fields','number','pull','radix','text'))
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


invalid = {
    'transaction': [[0,0],[1,0],[2,0],[3,0],[4,0],[5,0],[6,0],[7,0],[8,2],[9,0],[9,11],[11,0],[12,3],[13,0],[14,0],[15,0],[16,0]],
    'qualification': [[0,0],[1,0],[2,0],[3,2],[4,0],[4,6],[6,0],[7,0],[7,3],[9,0],[10,0],[11,0],[12,0],[13,0],[14,0],[15,2],[16,0],[17,0],[18,0],[19,0],[20,0],[21,0],[22,0],[23,0],[24,0]],
    'index': [[0,0],[1,0],[2,2],[3,0],[3,4]],
    'streams': [[0,0],[1,0],[2,0],[2,5],[4,0],[5,0],[6,0],[7,0],[8,0],[9,0],[10,0],[11,0]],
    'parent': [[0,0],[1,2],[2,0],[3,0]],
    'transfer': [[0,0],[1,0],[2,0],[3,0],[3,7]],
    'download': [[0,2],[1,2],[2,0],[3,0],[4,0],[5,0],[6,0],[7,3],[8,0],[9,0],[10,3]],
    'journal': [[0,0],[1,0],[2,0],[3,0],[4,0],[5,0],[6,0],[7,0],[8,0],[9,3]],
    'entries': [[0,0],[1,0]],
    'update': [[0,3],[1,0],[2,0],[3,0],[4,2],[5,0],[6,2]],
    'page': [[0,0],[1,0],[2,0],[3,2],[4,0],[5,0],[5,9],[7,256],[8,9]],
    'staged_at': [[0,0],[1,0],[2,2]],
    'pending': [[0,0],[1,0],[2,0],[3,0],[4,0],[5,3]],
    'keypair': [[0,1,1],[1,0,1],[1,1,0]],
    'objects': [[0,0],[1,0],[1,8],[2,0],[2,8]],
    'host': [[0,2],[1,2],[2,3]],
    'committed': [[0,2],[1,2],[2,2],[3,0]],
    'appstage': [[0,0],[0,10],[1,0],[1,10],[2,15],[2,17]],
    'staged': [[0,0],[0,6],[1,0],[1,6]],
    'held': [[0,3],[0,7],[1,3],[1,7],[2,3],[2,7]],
    'headlog': [[0,3],[1,3]],
    'durable': [[0,0],[0,10],[1,0],[1,10]],
    'complete': [[0,7],[0,9],[1,2],[2,1]],
    'trustledger': [[0,0],[0,12],[1,0],[1,12]],
    'verified': [[0,0],[0,1025],[1,1],[2,0],[3,0]],
    'authenticated': [[0,4],[0,6],[1,3],[2,3],[2,5],[3,31],[3,33],[4,31],[4,33]],
    'backup': [[0,0],[0,9],[1,0],[1,9]],
    'app': [[0,63],[0,65],[1,2],[2,1]],
    'signer': [[0,0,1],[0,6,1],[1,0,1],[1,6,1],[1,1,0],[2,9,1]],
    'places': [[0, 2], [1, 2], [2, 2], [3, 1], [3, 3]],
    'reader': [[0, 63], [0, 65], [1, 64], [2, 64], [3, 64]],
    'pages': [[0], [1], [2], [3]],
    'signatures': [[0, 0, 63], [0, 0, 65], [0, 2, 64], [1, 0, 0], [1, 2, 1]],
    'chain': [[0, 0], [1, 0], [1, 31], [1, 33]],
    'floor': [[0], [2], [4]],
    'parts': ([[op, n, 1, 1] for op in range(4) for n in (11, 13)] +
              [[op, 12, i, 1] for op in (1, 2, 3) for i in (0, 12)] + [[2, 12, 1, 0]]),
    'archive': [[0, 0, 1], [0, 1, 0], [1, 0, 1], [1, 1, 0]],
    'checkpoint': [[0, 3, 64], [0, 5, 96], [0, 4, 63], [0, 4, 65], [0, 4, 95], [0, 4, 97], [1, 4, 0], [2, 3, 0]],
    'prepared': [[8, 0, 2], [9, 0, 2], [1, 16, 2], [1, 17, 2], [4, 1, 0], [4, 1, 1], [4, 1, 6], [4, 1, 7]],
    'commit': [[0, 69, 0], [0, 0, 0], [1, 69, 1], [1, 70, 12], [1, 70, 13], [2, 70, 9], [2, 70, 11], [3, 70, 14], [3, 70, 16], [4, 70, 69]],
    'sync': [[0, 5], [0, 6], [1, 5], [1, 6]],
    'deadline': [[0, 1000000000], [1, 1000000000], [2, 1000000000], [3, 1000000000], [4, 0], [4, 1], [4, 3]],
    'origin': [[0, 0, 1], [0, 1, 4], [0, 1, 5], [1, 0, 0]],
}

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
        if suite in invalid:
            js += 'const invalid = '+json.dumps(invalid[suite])+'\n'
            js += 'const contract = m.laser_xtc_'+suite+'_contract\n'
            js += """for (const args of invalid) {
  v.setUint32(p,0xdeadbeef,true)
  const status=contract(...args,p)
  if (!status || v.getUint32(p,true)!==0xdeadbeef) throw Error('contract '+[...args,status])
}
console.log(invalid.length)
"""
        (work/'probe.js').write_text(js)
        output=run('node','probe.js')
        if suite=='lease' or suite in invalid:
            meta['contract_refusals'] = int(output)
            assert meta['contract_refusals'] == (7 if suite=='lease' else len(invalid[suite]))
        meta.update(wasm32=True, passed=True)
        print('Shared records:', tests, 'three-arm tests and Wasm passed')
    finally:
        if '--mutate' not in sys.argv:
            (folder/'evidence.json').write_text(json.dumps(meta, indent=2)+'\n')
