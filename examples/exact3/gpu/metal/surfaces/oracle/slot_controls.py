"""Check the current sample survivors and retain the earlier boundary controls."""
from pathlib import Path
import csv, json, os, re, shutil, subprocess
from slots import providers, completed

def controls():
    work=Path(os.environ['TMPDIR'])/'loan-controls'
    work.mkdir(exist_ok=True)
    for f in providers+['oracle/slots.lsrk','oracle/slot_bounds.rs']:
        shutil.copyfile(f,work/Path(f).name)
    source=work/'gm_surface_slots.lsrk'
    base=source.read_text()
    commands=[]
    def run(*args,negative=False):
        p=subprocess.run(args,cwd=work,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        cmd=' '.join(args).replace(os.environ['LASER'],'$LASER')
        commands.append(dict(command='cd $TMPDIR/loan-controls && '+cmd,exit=p.returncode))
        if bool(p.returncode)!=negative:
            print(p.stdout[-2000:])
            raise RuntimeError(cmd)
        return p.stdout
    def native(negative=False):
        run(os.environ['LASER'],'build',source.name,'--release','--lean','--emit-abi','abi','--static-lib','libslots.a')
        run('rustc','--edition=2024','-O','slot_bounds.rs','-L','.','-lstatic=slots','-o','bounds')
        output=run('./bounds',negative=negative)
        if negative: assert 'invalid log loan' in output,output
        return output
    rows=list(csv.DictReader(Path('oracle/surface_slots-mutations.tsv').read_text().splitlines(),delimiter='\t'))
    survivors=[row for row in rows if row['result']=='SURVIVED']
    assert [(r['line'],r['was']) for r in survivors]==[('33','<='),('67','true')]
    probes=native().splitlines()
    assert probes and all(line.startswith('loan ') for line in probes)
    refused=[]
    equivalents=[]
    def replay(negative=False):
        result=json.loads(run(os.environ['LASER'],'test','slots.lsrk','--json',negative=negative))
        completed(result,'slots.lsrk',negative=negative)
        return result
    positive=replay()
    legacy=[]
    try:
        for row in survivors:
            line=base.splitlines()[int(row['line'])-1]
            assert line.strip()==row['source'] and line.count(row['was'])==1
            mutant=line.replace(row['was'],row['became'])
            source.write_text(base.replace(line,mutant))
            if row['was']=='<=':
                result=replay(True)
                assert any(t['name']=='test_gm_surfaces_paced_source' and t['status']=='failed'
                           for t in result['entries'][0]['tests'])
                refused.append(mutant.strip())
            else:
                assert replay()['passed']==positive['passed']
                equivalents.append(mutant.strip())
        for row in [dict(line='77',was='<'),dict(line='77',was='and'),dict(line='92',was='false')]:
            line=base.splitlines()[int(row['line'])-1]
            assert base.count(line)==1
            if row['line']=='77':
                old='head<600' if row['was']=='<' else ' and '
                new='head<=600' if row['was']=='<' else ' or '
                assert line.count(old)==1
                source.write_text(base.replace(line,line.replace(old,new)))
                native(True)
                legacy.append(row['was'])
            else:
                for m in re.finditer('false',line):
                    equivalent=line[:m.start()].endswith('failed: ')
                    mutant=line[:m.start()]+'true'+line[m.end():]
                    source.write_text(base.replace(line,mutant))
                    result=json.loads(run(os.environ['LASER'],'test','slots.lsrk','--json',negative=not equivalent))
                    completed(result,'slots.lsrk',negative=not equivalent)
                    if equivalent:
                        legacy.append('equivalent incomplete reply')
                    else:
                        legacy.append(mutant.strip())
                        assert any(t['name']=='test_gm_surfaces_queued_size' and t['status']=='failed'
                                   for t in result['entries'][0]['tests'])
                    print(mutant.strip(),result['passed'],result['failed'],flush=True)
    finally:
        source.write_text(base)
    assert len(equivalents)==1
    return dict(probes=probes,refused=refused,equivalent=equivalents,legacy=legacy,commands=commands)

if __name__=='__main__':
    result=controls()
    print(result['probes'],result['refused'])
    p=Path('evidence.json')
    data=json.loads(p.read_text())
    data['rung2']['slot_controls']=result
    p.write_text(json.dumps(data,indent=2)+'\n')
