"""Replay the exact surviving faults with new, file-specific witnesses only."""
from pathlib import Path
import json,os,random,runpy,shutil,subprocess,sys
from sweep import inputs,root,folder,sweep,sha,compiler_pin,here

def refute(name,record=False):
    rows=sweep(name)
    original=(root/(name+'.lsrk')).read_text()
    kpath=Path(shutil.which('kmutate'))
    faults=runpy.run_path(str(kpath))['faults'](original)
    rng=random.Random(1)
    mutations=[]
    for category in (1,2,3):
        items=[m for m in faults if m[0]==category]
        rng.shuffle(items)
        mutations.extend(items)
    guard=folder/'guards'/(name+'.lsrk')
    survivors=[i for i,r in enumerate(rows) if r['result']=='SURVIVED']
    if not survivors: return rows
    prefix,suffix=inputs(name)
    files={'prefix':prefix+'\n','suffix':'\n'+suffix+'\n'+guard.read_text(),'filename':name+'.lsrk',
           'mutant.py':(folder/'mutant.py').read_text(),'wasm.mjs':(here/'oracle/wasm.mjs').read_text()}
    stamp={key:sha(value.encode()) for key,value in files.items()}
    stamp.update(compiler=compiler_pin(),sample=sha((folder/('sample-'+name+'.json')).read_bytes()),
                 script=sha(Path(__file__).read_bytes()),tool=sha(kpath.read_bytes()))
    path=folder/('guards/'+name+'.json')
    saved=json.loads(path.read_text()) if path.exists() else {}
    if saved.get('inputs')!=stamp:
        if not record: raise RuntimeError('missing supplemental checks for '+name)
        work=Path(os.environ['TMPDIR'])/'guards'/name
        work.mkdir(parents=True,exist_ok=True)
        for key,value in files.items(): (work/key).write_text(value)
        def refuses(text,show=False):
            (work/(name+'.lsrk')).write_text(text)
            for mode in ('fast','test'):
                run=subprocess.run(['python3','mutant.py',mode],cwd=work,capture_output=True,text=True)
                if run.returncode:
                    if show: print(run.stdout[-900:],run.stderr[-900:])
                    return mode
            return None
        assert not refuses(original,True)
        result={}
        for i in survivors:
            _,a,b,replacement=sorted(mutations[:40],key=lambda m:original.count('\n',0,m[1]))[i]
            row=rows[i]
            assert (original[a:b].strip(),replacement.strip() or '(removed)')==(row['was'],row['became'])
            result[str(i)]=refuses(original[:a]+replacement+original[b:])
            print(name,i,row['line'],result[str(i)],flush=True)
        saved=dict(inputs=stamp,results=result)
        path.write_text(json.dumps(saved,indent=2,sort_keys=True)+'\n')
    assert set(saved['results'])==set(map(str,survivors))
    for i in survivors:
        if saved['results'][str(i)] in ('fast','test'): rows[i]['result']='refused'
    return rows

if __name__=='__main__':
    for name in sys.argv[1:]: refute(name,True)
