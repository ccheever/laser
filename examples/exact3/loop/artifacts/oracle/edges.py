from pathlib import Path
import csv,hashlib,os,subprocess,tempfile,json,shutil,re
from assembly import assemble
from stage import stage_process

def digest(paths):
    return {str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in paths}

def inputs():
    return digest([Path('oracle',p) for p in ['edges.lsrk','edges.py','changed/products.tsv']])

def replay(folder,mutants):
    source=Path('products.lsrk')
    script=Path('oracle/wasm.js').read_text().split('function compare(')[0]+'at=base;assert.equal(call("edges"),0);assert.equal(call("last",0xffffffff,0xffffffff),0xffffffff)'
    def check(s):
        final=next(line for line in s.splitlines() if 'log.len: i+=1' in line or 'log.len: i+=1' in line)
        extra='\n@export_abi\npub fn lo_artifacts_last(end,length: u32) -> u32:\n\tvar i=end\n\t'+final.strip().replace('log.len','length')+'\n\treturn i\n'
        (folder/'artifacts.lsrk').write_text(assemble(source,s)+Path('oracle/edges.lsrk').read_text()+extra)
        wasm=folder/'edges.wasm'
        subprocess.run([os.environ['LASER'],'build','artifacts.lsrk','--target=wasm32','--lean','--dev','-o',wasm],cwd=folder,check=True,stdout=subprocess.DEVNULL)
        p=subprocess.run(['node','-',wasm],input=script,text=True,capture_output=True,timeout=30)
        if p.returncode: assert 'AssertionError' in p.stderr,p.stderr[:500]
        return p.returncode,p.stderr[:300]
    stage_process(folder)
    for p in Path('vendor/base').glob('*.lsrk'): shutil.copy(p,folder)
    code,err=check(source.read_text())
    assert code==0,err
    if not mutants: return
    results=[]
    with open('oracle/changed/products.tsv') as f:
        for row in csv.DictReader(f,delimiter='\t'):
            if row['result']!='SURVIVED': continue
            lines=source.read_text().splitlines(keepends=True)
            i=int(row['line'])-1
            old=lines[i]
            assert old.strip()==row['source']
            was=row['was']
            for m in re.finditer(re.escape(was),old):
                lines[i]=old[:m.start()]+row['became']+old[m.end():]
                code,_=check(''.join(lines))
                result=[i+1,m.start(),was,row['became'],code]
                print(result,flush=True)
                results.append(result)
    (folder.parent/'edges.json').write_text(json.dumps(dict(inputs=inputs(),results=results),indent=2)+'\n')
if __name__=='__main__':
    root=Path(os.environ['CARGO_TARGET_DIR'])/'artifacts'
    with tempfile.TemporaryDirectory(dir=root) as tmp: replay(Path(tmp),True)
