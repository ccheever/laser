"""Replay the retention and bounded-write primitives without joining other jobs."""
from pathlib import Path
import os,sys,re,json,tempfile,subprocess,shutil
import piece
parts={
    'retention':['retention.lsrk','names.lsrk','walk.lsrk','effects.lsrk','vendor/base/text.lsrk'],
    'segments':['segments.lsrk','names.lsrk','vendor/base/number.lsrk','vendor/base/fields.lsrk']
}

def source(key,folder):
    for file in parts[key]:
        if file.startswith('vendor/'): shutil.copyfile(file,folder/Path(file).name)
    code=Path(key+'.lsrk').read_text()
    if key=='retention':
        code='from "text.lsrk" import base_compare\n'+code
        code+=piece.body('names','lo_storage_is')
        for name in ['request','finish','item']: code+=piece.body('effects','lo_storage_'+name)
        for name in ['end','hex','contains','buffer']: code+=piece.body('walk','lo_storage_'+name)
    else:
        code='from "number.lsrk" import base_digits\n'+code
        code+=piece.body('names','lo_storage_fixed')
    return code+piece.body('names','lo_storage_put')+'\n'+piece.tests(key)

def probe(key,full):
    with tempfile.TemporaryDirectory() as d:
        folder=Path(d)
        text=source(key,folder)
        names=re.findall(r'pub fn (test_lo_storage_\w+)\(\)',text)
        assert names
        f=folder/'part.lsrk'
        laser=os.environ['LASER']
        if full:
            f.write_text(text)
            r=json.loads(subprocess.check_output([laser,'test',f.name,'--json'],cwd=folder))
            assert r['ok'] and not r['entry_errors'] and len(r['entries'])==1
            assert r['entries'][0]['status']=='complete' and r['passed']==len(names)
            return
        calls=['@export_abi','pub fn lo_storage_probe() -> u32:']
        calls.extend(f'\tif not {name}(): return {i+1}' for i,name in enumerate(names))
        f.write_text(text+'\n'+'\n'.join(calls)+'\n\treturn 0\n')
        subprocess.run([laser,'build',f.name,'--dev','--lean','--target=wasm32','-o','batch.wasm'],
                       check=True,cwd=folder,stdout=subprocess.DEVNULL)
        node=subprocess.check_output(['node','-p','process.execPath'],text=True).strip()
        n=int(subprocess.check_output([node,Path('oracle/probe.cjs').resolve(),'batch.wasm'],cwd=folder,timeout=15))
        if n: raise SystemExit(names[n-1])

if __name__=='__main__': probe(sys.argv[1],len(sys.argv)>2)
