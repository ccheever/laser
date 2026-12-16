from pathlib import Path
import csv,subprocess,tempfile,json,os
import check as c
import sweep

def cases():
    for file in c.order:
        for row in csv.DictReader(open('oracle/'+file+'.tsv'),delimiter='\t'):
            if row['result']=='SURVIVED': yield row

def verify():
    data=json.loads(Path('oracle/guards.json').read_text())
    assert data['inputs']==inputs()
    assert data['results']==[expected(r) for r in cases()]
    return data['results']

def inputs():
    return {k:sweep.digest(Path('oracle')/k) for k in ('guards.py','guards.js','audit.json')}

def expected(r):
    equivalent=r['file']=='subset.lsrk' and r['was']=='>'
    return dict(file=r['file'],line=int(r['line']),change=r['became'],status='equivalent' if equivalent else 'refused')

def main():
    sweep.verify()
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as temp:
        c.work=Path(temp)
        source=c.stage()
        (c.work/'guards.js').write_text(Path('oracle/wasm.js').read_text()+'\n'+Path('oracle/guards.js').read_text())
        results=[]
        for row in [None,*cases()]:
            if row:
                name=row['file']
                lines=Path(name).read_text().splitlines(keepends=True)
                i=int(row['line'])-1
                assert lines[i].strip()==row['source'] and row['was'] in lines[i]
                lines[i]=lines[i].replace(row['was'],row['became'],1)
                (c.work/'dispatch.lsrk').write_text(source.replace(Path(name).read_text(),''.join(lines)))
            c.run([c.laser,'build','dispatch.lsrk','--release','--lean','--target=wasm32','-o','dispatch.wasm','--json'])
            p=subprocess.run(['node','guards.js','dispatch.wasm',c.vectors],cwd=c.work,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
            if p.returncode: assert 'AssertionError' in p.stdout or 'RuntimeError' in p.stdout,p.stdout[-900:]
            if row:
                result=expected(row)
                print(result,p.returncode,flush=True)
                assert bool(p.returncode)==(result['status']=='refused'),p.stdout[-900:]
                results.append(result)
            else: assert p.returncode==0,p.stdout[-900:]
        Path('oracle/guards.json').write_text(json.dumps(dict(inputs=inputs(),results=results),indent=2)+'\n')
if __name__=='__main__': main()
