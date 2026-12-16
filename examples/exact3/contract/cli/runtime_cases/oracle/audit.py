from pathlib import Path
import csv, hashlib, json, os, shutil, subprocess
import linker

def audit(work,groups):
    stats={}
    for group in groups:
        f=Path(group+'.lsrk')
        src=(work/(group+'_replay.lsrk')).read_text()
        header,tests=src.split(f.read_text(),1)
        stage=work/('mutate-'+group)
        stage.mkdir(exist_ok=True)
        (stage/'header').write_text(header)
        (stage/'tests').write_text(tests)
        shutil.copy(f,stage/'body.lsrk')
        for path in ['oracle/fault.py','oracle/wasm.js']:shutil.copy(path,stage)
        if group=='driver':
            for path in ['compile_call.lsrk','shared.lsrk']:shutil.copy(work/path,stage)
        if group=='lookup':shutil.copy(work/'text.lsrk',stage)
        digest=hashlib.sha256(os.environ['K_PIN'].encode())
        for path in sorted(stage.iterdir()):
            digest.update(path.name.encode()+path.read_bytes())
        digest.update(Path(__file__).read_bytes())
        digest.update(Path('oracle/linker.py').read_bytes())
        cmd=['kmutate','body.lsrk','--root','.','--fast','python3 fault.py',
             '--run','python3 fault.py full','--max','40','--jobs','2','--seed','1','--out','../'+group+'.tsv']
        digest.update(str(cmd).encode())
        saved=Path('oracle')/(group+'.audit.json')
        if not saved.exists() or json.loads(saved.read_text())['digest']!=digest.hexdigest():
            opts=linker.test_env(work,linker.probe(work))
            print('Mutating',group,flush=True)
            with (work/(group+'.audit')).open('w') as log:
                p=subprocess.run(cmd,cwd=stage,env=opts,stdout=log,stderr=subprocess.STDOUT)
            if p.returncode not in [0,1]: raise RuntimeError((work/(group+'.audit')).read_text()[-500:])
            with (work/(group+'.tsv')).open() as inp: rows=list(csv.DictReader(inp,delimiter='\t'))
            assert rows and all(r['result'] in ('refused','SURVIVED') for r in rows)
            saved.write_text(json.dumps(dict(digest=digest.hexdigest(),command=cmd,rows=rows),indent=2)+'\n')
        rows=json.loads(saved.read_text())['rows']
        survivors=[r for r in rows if r['result']=='SURVIVED']
        stats[group]=dict(tried=len(rows),refused=len(rows)-len(survivors),survivors=survivors)
        print(group,stats[group],flush=True)
    return stats
