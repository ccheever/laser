"""Reject unexpected, missing or stale survivors. Recheck the full control join."""
import csv, hashlib, json, os, subprocess, sys
from pathlib import Path
from audit import audit, float_literals
from previous import previous, source as joined
from results import validate

def digest(data):
    return hashlib.sha256(data).hexdigest()

def read(path):
    with path.open() as f: return list(csv.DictReader(f,delimiter='\t',quoting=csv.QUOTE_NONE))

def key(row):
    return tuple(row[k] for k in ('file','line','was','became'))

def report(out,prior=None,*archives):
    from receipts import current
    from mutants import select
    batches={"current":current()}
    modules=Path('modules').read_text().split()
    reasons=read(Path('mutation-survivors.tsv'))
    assert all(r['reason'].strip() for r in reasons)
    allowed={key(r) for r in reasons}
    assert len(allowed)==len(reasons)
    survivors=[]
    body,vectors,src=joined(Path('.'))
    names=[f for f in modules if not f.startswith('vendor/')]
    counts=previous(prior,src,names,batches,archives) if prior else {}
    reused=sorted(counts)
    pin=os.environ.get('K_PIN') or os.environ['LASER_PIN']
    binary=digest(Path(os.environ['LASER']).read_bytes())
    for name in modules:
        if name.startswith('vendor/'): continue
        if name in reused:
            notes=[key(r) for r in read(prior/'mutation-survivors.tsv') if r['file']==name]
            assert len(notes)==counts[name]['survived'],name
            survivors.extend(notes)
            continue
        results=read(out/(name.replace('/','-')+'.tsv'))
        source=Path(name).read_text().splitlines()
        receipt=(out/(name.replace('/','-')+'.count')).read_text().strip()
        assert len(results)==int(receipt),name
        for row in results:
            assert row['file']==name and row['result'] in ('refused','SURVIVED'),row
            assert source[int(row['line'])-1].strip().startswith(row['source']),row
            if row['result']=='SURVIVED': survivors.append(key(row))
        counts[name]=dict(seeded=len(results),refused=sum(r['result']=='refused' for r in results),
                          survived=sum(r['result']=='SURVIVED' for r in results),
                          sha256=digest(Path(name).read_bytes()),laser=pin,compiler_sha256=binary,
                          batch='current',selected_sha256=digest(select(src,file=Path(name).read_text()).encode()))
    assert sorted(survivors)==sorted(allowed),(set(survivors)-allowed,allowed-set(survivors))
    audit(src)
    float_literals('\n'.join(Path(x).read_text() for x in modules if not x.startswith('vendor/')))
    control=out/'control.lsrk'
    control.write_text(src)
    laser=os.environ['LASER']
    wasm=out/'control.wasm'
    raw=subprocess.check_output([laser,'test',control,'--json','--native-timeout-ms','3600000'],text=True)
    tests=validate(control,raw)['tests']
    print(tests,'native tests passed per arm')
    subprocess.run([laser,'build',control,'--target=wasm32','--lean','--release',
                    '--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=1048576','-o',wasm],check=True)
    result=subprocess.check_output(['node','oracle/wasm.mjs',wasm],text=True)
    assert int(result.split()[0])==tests
    print(result.strip())
    data=dict(command='./check.sh sweep',laser=os.environ.get('K_PIN') or os.environ['LASER_PIN'],files=counts,control_tests_per_arm=tests,
              seeded=sum(r['seeded'] for r in counts.values()),refused=sum(r['refused'] for r in counts.values()),
              survivors=len(survivors),timed_out=0,source_sha256=digest(body.encode()),
              vectors_sha256=digest(vectors),suite_sha256=digest(src.encode()),
              compiler_sha256=digest(Path(laser).read_bytes()))
    data.update(checkout=batches['current'],batches=batches,
                survivors_sha256=digest(Path('mutation-survivors.tsv').read_bytes()))
    if prior:
        data['reused']=reused
        data['rerun']=[n for n in names if n not in reused]
        data['command']='python3 oracle/sweep.py '+' '.join(data['rerun'])+' && python3 oracle/seed_report.py PREVIOUS_CRATE [ORIGINAL_ARCHIVES...]'
        print('Reused',len(reused),'unchanged files. Reran',data['rerun'])
    print(data['seeded'],'seeded,',data['refused'],'refused,',len(survivors),'explained')
    (out.parent/'mutation-evidence.json').write_text(json.dumps(data,indent=2)+'\n')

if __name__=='__main__':
    report(Path(os.environ['TMPDIR'])/'seeds',*map(Path,sys.argv[1:]))
