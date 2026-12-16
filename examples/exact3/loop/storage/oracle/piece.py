"""Build just the changed fragment and its fixed cases."""
from pathlib import Path
import json, os, re, shutil, subprocess, sys, tempfile

parts={
    'routing':['routing.lsrk','names.lsrk','effects.lsrk'],
    'render':['render.lsrk','names.lsrk','walk.lsrk','vendor/base/text.lsrk','debug_table.lsrk'],
}
def tests(key):
    return Path('oracle',key+'_test.lsrk').read_text()

def body(file,fn):
    src=Path(file+'.lsrk').read_text()
    i=src.index('fn '+fn+'(')
    return src[i:].split('\n\n',1)[0]+'\n'

def source(key,folder):
    file=Path(key+'.lsrk').read_text()
    code=body('names','lo_storage_put')
    if key=='routing':
        shutil.copyfile(os.environ.get('LO_STORAGE_TYPES','../types.lsrk'),folder/'types.lsrk')
        code+=body('names','lo_storage_fixed')+body('effects','lo_storage_destinations')
    elif key=='render':
        shutil.copyfile('vendor/base/text.lsrk',folder/'text.lsrk')
        code+=body('walk','lo_storage_end')+Path('debug_table.lsrk').read_text()
    return file+'\n'+code+'\n'+tests(key)

def probe(key,full=False):
    with tempfile.TemporaryDirectory() as d:
        folder=Path(d)
        text=source(key,folder)
        tests=re.findall(r'pub fn (test_lo_storage_\w+)\(\)',text)
        assert tests
        f=folder/'piece.lsrk'
        laser=os.environ['LASER']
        if full:
            f.write_text(text)
            r=json.loads(subprocess.check_output([laser,'test',f.name,'--json'],cwd=folder))
            assert r['ok'] and not r['entry_errors'] and len(r['entries'])==1
            assert r['entries'][0]['status']=='complete' and r['passed']==len(tests)
            return
        calls=['@export_abi','pub fn lo_storage_probe() -> u32:']
        calls.extend(f'\tif not {name}(): return {i+1}' for i,name in enumerate(tests))
        f.write_text(text+'\n'+'\n'.join(calls)+'\n\treturn 0\n')
        subprocess.run([laser,'build',f.name,'--dev','--lean','--target=wasm32','-o','batch.wasm'],
                       check=True,cwd=folder,stdout=subprocess.DEVNULL)
        n=int(subprocess.check_output(['node',Path('oracle/probe.cjs').resolve(),'batch.wasm'],cwd=folder))
        if n: raise SystemExit(tests[n-1])

if __name__=='__main__': probe(sys.argv[1],len(sys.argv)>2)
