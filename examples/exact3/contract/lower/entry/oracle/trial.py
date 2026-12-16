"""Single-file mutation command. All inputs are local to the isolated stage."""
from pathlib import Path
import os,subprocess,re,sys,json
name=sys.argv[1]
laser=os.environ['LASER']
def call(*args):
    subprocess.run(args,check=True)
src=Path('prefix').read_text()+Path(name+'.lsrk').read_text()
if sys.argv[2]=='fast':
    src+='\n'+Path('tests').read_text()
    names=re.findall(r'^pub fn (test_cl_\w+)\(',src,re.M)
    assert names
    Path('constants.lsrk').write_text(src.replace('pub fn test_cl_', '@export_abi\npub fn test_cl_'))
    flags=[a for n in names for a in ('--wasm-export','laser_'+n)]
    call(laser,'build','constants.lsrk','--dev','--lean','--target=wasm32',*flags)
    call('node','constants.js',*names)
else:
    Path('test.lsrk').write_text(src+'\n'+Path('tests').read_text())
    output=json.loads(subprocess.check_output([laser,'test','test.lsrk','--json']))
    assert output['ok'] and output['passed'] and output['entries'][0]['status']=='complete'
    Path('native.lsrk').write_text(src)
    call(laser,'build','native.lsrk','--release','--lean',*Path('options').read_text().split(),
         '--emit-abi','native','--static-lib','libtrial.a')
    Path('abi').mkdir(exist_ok=True)
    Path('abi/'+name+'.rs').write_bytes(Path('native/native.rs').read_bytes())
    call('rustc','--edition=2024','driver.rs','-L','.','-l','static=trial','-o','driver')
    call('./driver','512')
