"""Rebuild the reference publications and reproduce pre-web failures."""
from pathlib import Path
import os,sys,platform,tempfile,json,subprocess,hashlib,shlex,re
from grouped import sheets

def stock(work,stage):
    rust=Path(os.environ['RUST_TREE']).resolve()
    runner=['python3','-B','../oracle/offline.py'] if platform.system()=='Linux' else []
    groups=Path(tempfile.mkdtemp(dir=work,prefix='stock-groups-'))
    env=dict(os.environ,EXACT_GROUPED_OUT=str(groups),EXACT_GROUPED_SOURCE='http://127.0.0.1:8080',
             EXACT_KEYED_STACK_OUT=tempfile.mkdtemp(dir=work,prefix='stock-keyed-'),RUST_TEST_THREADS='2')
    for package,name,args in [
        ('exact-static-web','grouped_list',['--ignored']),
        ('exact-static-web','keyed-stack',['--ignored']),
        ('exact-painted','pixels',['--exact','display_lists_draw_exact2s_pixels'])]:
        cmd=runner+['cargo','test','--offline','--locked','--manifest-path',str(rust/'Cargo.toml'),
              '-p',package,'--test',name,'--']+args
        path=work/('stock-'+name+'.log')
        with path.open('w') as log:
            result=subprocess.run(cmd,env=env,stdout=log,stderr=subprocess.STDOUT)
        data=path.read_text(errors='replace')
        summary=re.findall(r'(?m)^test result: .*',data)
        print('stock',name,summary[-1:] or data[-400:],flush=True)
        stage[name]={'command':shlex.join(cmd).replace(str(rust),'$RUST_TREE'),'exit':result.returncode,'summary':summary[-1:]}
        if result.returncode!=0:
            detail='---- '+data.split('\n---- ',1)[-1]
            detail=detail.replace(str(rust),'$RUST_TREE').replace(str(work),'$TMPDIR')
            detail=detail.replace(os.environ['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR').replace(str(Path.home()),'$HOME')
            Path('oracle/failures/stock-'+name+'.txt').write_text(detail.rstrip()+'\n')
        if name=='grouped_list':
            assert result.returncode==0 and summary,data[-600:]
            products={str(f.relative_to(groups)):hashlib.sha256(f.read_bytes()).hexdigest() for f in sorted(groups.rglob('*')) if f.is_file()}
            compared=sheets(groups)
            if 'record' in sys.argv:
                Path('oracle/products.json').write_text(json.dumps(products,indent=2)+'\n')
                Path('oracle/sheets.json').write_text(compared)
            assert products==json.loads(Path('oracle/products.json').read_text())
            assert compared==Path('oracle/sheets.json').read_text()
            stage[name]['files']=len(products)

if __name__=='__main__':
    work=Path(os.environ['TMPDIR']).resolve()
    data={}
    stock(work,data)
    (work/'controls.json').write_text(json.dumps(data,indent=2)+'\n')
