"""Preserve original replay hashes. Run fresh files with a focused fast stage."""
from pathlib import Path
import json,os
import mutate

groups={'ledger':['ledger','empty_ledger'],'publication':['publication','style_rows']}

def sweep(root,work,parts,tests,source,run):
    pin=os.environ['K_PIN']
    legacy=[f for f in parts if Path(f).stem not in groups]
    def fast(label,*cmd,**kwargs):
        check=cmd[cmd.index('--run')+1]
        return run(label,*cmd,'--fast',check,**kwargs)
    out={}
    for file in legacy:
        path=root/'oracle/sweeps'/(Path(file).stem+'.json')
        prev=json.loads(path.read_text()) if path.exists() else {}
        # The original campaign's pin is part of its verified digest.
        # Recompute that digest with the recorded compiler for cache hits.
        old=prev.get('compiler',pin)
        os.environ['K_PIN']=old
        def cached(*args,**kwargs):
            raise LookupError('changed fixed replay')
        try:
            out.update(mutate.sweep(root,work,[file],tests,source,cached))
        except LookupError:
            os.environ['K_PIN']=pin
            out.update(mutate.sweep(root,work,[file],tests,source,fast))
            old=pin
        finally:
            os.environ['K_PIN']=pin
        if 'compiler' not in out[file]:
            out[file]['compiler']=old
            path.write_text(json.dumps(out[file],indent=2)+'\n')
    for file in parts:
        name=Path(file).stem
        if name not in groups: continue
        cases=['test_cl_elements_'+n for n in groups[name]]
        path=root/'oracle/sweeps'/(name+'.json')
        archive=json.loads(path.read_text()) if path.exists() else {}
        fragment=(root/file).read_bytes()
        body='\n'.join(l for l in fragment.decode().splitlines() if not l.startswith('from '))
        assert source.count(body)==1
        inputs=[Path(__file__).read_bytes(),(root/'oracle/mutate.py').read_bytes(),
                (work/'types.lsrk').read_bytes(),fragment,mutate.focus(source+tests,cases).encode(),str(cases).encode()]
        key=lambda compiler:mutate.digest(inputs+[compiler.encode()])
        if archive and archive['hash']==key(archive['compiler']):
            out[file]=archive
            continue
        os.environ['ELEMENT_WORK']=str(work)
        (work/'template').write_text(source.replace(body,'// MUTATED FILE')+tests)
        replay='python3 -B oracle/mutate.py '+file+' '
        tsv=work/(name+'.tsv')
        tsv.unlink(missing_ok=True)
        run('km-'+name,'kmutate',file,'--root','.','--fast',replay+cases[0],
            '--run',replay+' '.join(cases),'--max','40','--jobs','2','--timeout','30','--out',tsv,cwd=root)
        data=[r.split('\t') for r in tsv.read_text().splitlines()]
        rows=[dict(zip(data[0],r)) for r in data[1:]]
        for row in rows: row.pop('seconds',None)
        out[file]=dict(hash=key(pin),compiler=pin,rows=rows)
        path.write_text(json.dumps(out[file],indent=2)+'\n')
        print(file,len(rows),sum(r['result']=='SURVIVED' for r in rows),flush=True)
    return out
