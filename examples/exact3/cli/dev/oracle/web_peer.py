"""Exercise the upstream development session with the CLI generation controller."""
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

root=Path(__file__).resolve().parents[1]
vendor=root/'vendor/web'
report=dict(compiler=os.environ.get('K_PIN') or os.environ['LASER_PIN'],exact3=os.environ['EXACT3_PIN'],commands=[])


def run(*command):
    result=subprocess.run(command,cwd=w,text=True,capture_output=True)
    report['commands'].append(dict(command=' '.join(command).replace(os.environ['LASER'],'$LASER'),exit=result.returncode))
    if result.returncode:
        print(result.stdout[-1300:],result.stderr[-780:])
        result.check_returncode()
    return result.stdout


with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as path:
    w=Path(path)
    shutil.copy(vendor/'types.lsrk',w)
    body=(vendor/'publication/entry.lsrk').read_text()+'\n'+(vendor/'publication/tag.lsrk').read_text()
    body+='\n'+(root/'publish.lsrk').read_text().split('// A failing build')[0]
    tests=(root/'oracle/web_peer.lsrk').read_text()
    (w/'peer.lsrk').write_text(body+'\n'+tests)
    laser=os.environ['LASER']
    results=json.loads(run(laser,'test','peer.lsrk','--json'))
    assert results['ok'] and results['passed']==4 and results['arms']==['native-o3','native-asan-ubsan','pilot']
    report['tests']=results
    names=['laser_'+name for name in re.findall(r'pub fn (test_xcli_\w+)',tests)]
    (w/'peer.lsrk').write_text(body+'\n'+tests.replace('pub fn test_', '@export_abi\npub fn test_'))
    exports=[s for n in names for s in ['--wasm-export',n]]
    for target,flags in [('native',['--static-lib','libpeer.a']),('wasm32',['--target=wasm32',*exports])]:
        result=json.loads(run(laser,'build','peer.lsrk','--release','--lean',*flags,'--json'))
        assert result['ok'] and result['verification_mode']=='lean4'
        report[target]=dict(approved=result['lean_approved'],residual=result['lean_total']-result['lean_approved'])
    (w/'test.mjs').write_text("""
import fs from 'node:fs'
import assert from 'node:assert/strict'
const {instance:{exports:k}}=await WebAssembly.instantiate(fs.readFileSync('peer.wasm'))
const ptr=k.memory.grow(1)*65536
const output=new Uint8Array(k.memory.buffer,ptr,1)
for (const name of process.argv.slice(2)) {
    output[0]=0
    assert.equal(k[name](ptr),0)
    assert.equal(output[0],1)
}
""")
    run('node','test.mjs',*names)
    report['wasm32']['calls']=len(names)
    (root/'web-peer.json').write_text(json.dumps(report,indent=2)+'\n')
    print('Web publication',results['passed'],report['native'],report['wasm32'])
