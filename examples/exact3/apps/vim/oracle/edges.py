from pathlib import Path
import os,json,subprocess,re
root=Path.cwd()
pkg={'harness':'harness-terminal','llp':'llp-terminal','vim':'exact-vim'}[root.name]
work=Path(os.environ['CARGO_TARGET_DIR'])/('app-'+pkg)
laser=os.environ['LASER']
e=json.loads(Path('evidence.json').read_text())
pin=subprocess.check_output(['git','-C',Path(laser).resolve().parent,'rev-parse','HEAD'],text=True).strip()
if e['compiler']!=pin: raise SystemExit('rerun the main gate at this pin')
src=[Path('vendor/base/003/text.lsrk').read_text()]
if root.name=='harness': src.append(Path('vendor/base/003/checksum.lsrk').read_text())
src.extend(Path(name+'.lsrk').read_text() for name in Path('order').read_text().split())
src.append(Path('oracle/edges.lsrk').read_text())
(work/'edges.lsrk').write_text('\n'.join(src))
cmds=[]
def stage(*cmd):
    log=subprocess.check_output(cmd,cwd=work,text=True,stderr=subprocess.STDOUT)
    print(log[-320:],flush=True)
    cmds.append(' '.join(map(str,cmd)).replace(laser,'laser').replace(str(root),'.'))
    return log
total=int(re.search(r'(\d+)/\d+ passed',stage(laser,'test','edges.lsrk'))[1])
stage(laser,'build','edges.lsrk','--target=wasm32','--release','--lean','--wasm-ld-arg','-zstack-size=1048576')
wasm=stage('node',root/'oracle/wasm.js','edges.wasm')
if 'matched '+str(total)+' Wasm tests' not in wasm: raise SystemExit(wasm)
e['private_boundaries']={'commands':cmds,'native_and_wasm':total}
Path('evidence.json').write_text(json.dumps(e,indent=2)+'\n')
