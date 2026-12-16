"""Run committed replay cases as wasm exports for the per-file sweep."""
from pathlib import Path
import os,re,subprocess,tempfile,sys,shutil
from replay import prepare

with tempfile.TemporaryDirectory() as work:
    d=Path(work)
    prepare(d)
    test={'cli':'responses','define':'vectors','origins':'maps','policy':'rules','local':'bindings','driver':'harness','admission':'flows','sourcemap':'direct'}[sys.argv[1]]
    if test!='vectors': shutil.copy('oracle/'+test+'.lsrk',d)
    p=d/(test+'.lsrk')
    src=p.read_text()
    if test=='bindings': src+=Path('oracle/local_requests.lsrk').read_text()
    if test=='maps': src+=Path('oracle/offsets.lsrk').read_text()
    if test=='rules':
        src+=Path('oracle/guards.lsrk').read_text()
        more=Path('oracle/requests.lsrk').read_text().split('\n',1)
        src=src.replace('import ts_normalize','import '+more[0].split('import ')[1]+', ts_normalize')+'\n'+more[1]
    if test=='flows':
        from prepare import sources
        sources(d)
        src=Path('admission.lsrk').read_text()+src.split('\n',1)[1]+Path('oracle/prelude.lsrk').read_text()
    if test=='harness': src=Path('driver.lsrk').read_text()+src.split('\n',1)[1]+Path('oracle/driver_limits.lsrk').read_text()+Path('oracle/manifest.lsrk').read_text().split('\n',1)[1]
    if test=='direct': src+=Path('oracle/fileindex.lsrk').read_text()
    if sys.argv[1] in ('policy','cli'):
        extra=Path('oracle/format.lsrk').read_text().split('\n',2)
        idx=0 if test=='rules' else 1
        src=extra[1-idx]+'\n'+src.replace('import ts_', 'import '+extra[idx].split(' import ')[1]+', ts_',1)+'\n'+extra[2]+Path('oracle/probes.lsrk').read_text()
    names=re.findall(r'fn (test_\w+)\(',src)
    assert names
    p.write_text(src.replace('fn test_','@export_abi\npub fn test_'))
    subprocess.run([os.environ['LASER'],'build',p.name,'--lean','--target=wasm32','--release'],cwd=d,check=True,stdout=subprocess.DEVNULL)
    subprocess.run(['node','-e','''
const e=new WebAssembly.Instance(new WebAssembly.Module(require('fs').readFileSync(process.argv[1]))).exports
const p=e.__heap_base.value
e.memory.grow(1)
const bytes=new Uint8Array(e.memory.buffer)
for (const name of process.argv.slice(2)){
  bytes[p]=0
  if (e['laser_'+name](p)!==0 || bytes[p]!==1) throw Error(name)
}
''',test+'.wasm',*names],cwd=d,check=True,timeout=15)
    print(len(names))
