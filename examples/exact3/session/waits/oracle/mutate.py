"""One kmutate candidate. Lean build and native replay from committed vectors."""
import re, subprocess, tempfile
from pathlib import Path
import check, replay
from check import d,env,laser,run

def program():
    # The wait functions under mutation call no dependency beyond these.
    text=check.join(small=True)
    shared=Path(env.get('WAIT_TYPES','../types.lsrk'))
    types=(shared if shared.is_file() else d/'types.lsrk').read_text()
    revs=check.replay(Path('oracle/revisions.tsv').read_text().splitlines())
    return '\n'.join([types,text,*revs,*replay.suite(small=True),Path('oracle/edges.lsrk').read_text()])

def verify(text):
    with tempfile.TemporaryDirectory(dir=env.get('WAIT_MUTATIONS',d)) as tmp:
        env['OUT_DIR']=env['TMPDIR']=tmp
        folder=Path(tmp)
        src=folder/'candidate.lsrk'
        src.write_text(text)
        log=run(laser,'build',src,'--dev','--lean','--emit-abi',folder)
        obj=Path(re.search(r'^  obj: (.+)$',log,re.M)[1])
        names=re.findall(r'^pub fn (test_ses_\w+)\(',text,re.M)
        assert names
        body=['#include "candidate.h"','#include <stdio.h>','int main(void){bool ok;']
        for name in names:
            body.append(f'if(laser_{name}(&ok)||!ok){{puts("FAIL {name}");return 1;}}')
        body.append('return 0;}')
        c=folder/'replay.c'
        c.write_text('\n'.join(body))
        run('clang','-O0',c,obj,'-lm','-o',folder/'driver')
        try:
            result=subprocess.run([folder/'driver'],timeout=60)
        except subprocess.TimeoutExpired:
            if 'WAIT_MUTATIONS' in env:
                (Path(env['WAIT_MUTATIONS'])/'driver-timeout').touch()
            raise
        return result.returncode==0

def focus(source,path):
    # Direct callers only. The fallback runs the whole wait replay,
    # including indirect calls across files. Keep every non-test helper.
    defined=set(re.findall(r'^(?:pub )?fn (\w+)\(',path.read_text(),re.M))
    def select(m):
        return m[0] if defined.intersection(re.findall(r'\b(\w+)\(',m[0])) else ''
    result=re.sub(r'^pub fn test_ses_.*\n(?:[ \t].*\n|\n)*',select,source+'\n',flags=re.M)
    assert 'pub fn test_ses_' in result and len(result)<len(source),path
    return result


if __name__=='__main__':
    import sys
    source=program()
    if sys.argv[1:]:
        assert sys.argv[1]=='--fast' and len(sys.argv)==3
        source=focus(source,Path(sys.argv[2]))
    raise SystemExit(0 if verify(source) else 1)


def digest(data):
    import hashlib
    return hashlib.sha256(data).hexdigest()


def group_hash(paths):
    import json
    hashes={str(p):digest(p.read_bytes()) for p in paths if p.is_file()}
    assert hashes
    return digest(json.dumps(hashes,sort_keys=True).encode())


def inputs():
    # Fingerprint what the two replay commands actually read, including
    # the complete joined K graph and every unmodified vendored file.
    return dict(compiler=env['K_PIN'],shared=digest(Path('../types.lsrk').read_bytes()),
                vendor=group_hash(Path('vendor').rglob('*')),
                scripts=group_hash(map(Path,('sources.order','oracle/check.py','oracle/mutate.py','oracle/replay.py'))),
                vectors=group_hash([Path('oracle/revisions.tsv'),Path('oracle/cases.jsonl'),
                                    *Path('oracle').glob('*.lsrk')]),
                joined=digest(program().encode()),seed=41,limit=40)


def suite():
    import csv,json
    work=d/'mutations'
    work.mkdir(exist_ok=True)
    env['WAIT_TYPES']=str(Path('../types.lsrk').resolve())
    env['WAIT_MUTATIONS']=env['TMPDIR']=str(work)
    timeout_marker=work/'driver-timeout'
    timeout_marker.unlink(missing_ok=True)
    manifest=Path('oracle/mutation-pins.json')
    history=Path('oracle/mutations.tsv')
    old=json.loads(manifest.read_text())
    assert old['rows']==digest(history.read_bytes())
    with history.open() as f:
        previous=list(csv.DictReader(f,delimiter='\t'))
    rows=[]
    pins={}
    changed=[]
    samples={}
    context=inputs()
    for src in sorted(Path('.').glob('*.lsrk')):
        fingerprint=dict(source=digest(src.read_bytes()),compiler=env['K_PIN'])
        prior=old['files'].get(src.name,{})
        if old.get('inputs')==context and prior==fingerprint:
            saved=[r for r in previous if r['file']==src.name]
            assert len(saved)==old['samples'][src.name] and 0<len(saved)<=context['limit']
            samples[src.name]=len(saved)
            print('Retaining',src,prior['compiler'],len(saved),flush=True)
            rows.extend(saved)
            pins[src.name]=prior
            continue
        path=work/(src.stem+'.tsv')
        path.unlink(missing_ok=True)
        limit=context['limit']
        log=run('kmutate',src,'--root','.','--fast',f'python3 oracle/mutate.py --fast {src}',
                '--run','python3 oracle/mutate.py','--seed',str(context['seed']),'--max',str(limit),'--jobs','2','--out',path,allow=True)
        print(log,flush=True)
        assert not timeout_marker.exists(),'replay driver timed out'
        assert 'unchanged copy passed' in log
        with path.open() as f:
            current=list(csv.DictReader(f,delimiter='\t'))
        possible=int(re.search(r'(\d+) possible faults',log)[1])
        assert len(current)==min(limit,possible) and all(r['file']==src.name for r in current)
        samples[src.name]=len(current)
        rows+=current
        pins[src.name]=fingerprint
        changed.append(src.name)
    audit=old['audit']
    script=digest(Path('oracle/audit.py').read_bytes())
    if changed or audit.get('source')!=script or audit.get('compiler')!=env['K_PIN']:
        result=json.loads(run('python3','oracle/audit.py').splitlines()[-1])
        audit=dict(source=script,compiler=env['K_PIN'],**result)
    assert audit['refused']==[f'M{i:02}' for i in range(1,15)]+[f'A{i:02}' for i in range(1,15) if i!=9]
    assert audit['equivalent']==['A09','E01','E02']
    assert not timeout_marker.exists()
    counts=summarize(rows)
    assert counts.keys()==pins.keys()
    if changed or audit!=old['audit']:
        record=dict(inputs=context,files=pins,samples=samples,audit=audit,rows=digest(history.read_bytes()))
        manifest.write_text(json.dumps(record,indent=2)+'\n')
    for name in counts:
        counts[name]['compiler']=pins[name]['compiler']
    return dict(files=counts,inputs=context,audit_refused=audit['refused'],audit_compiler=audit['compiler'],
                audit_equivalent=audit['equivalent'],swept=changed,ledger=digest(history.read_bytes()))


def summarize(rows):
    import csv
    why=set()
    with Path('mutation-survivors.tsv').open() as f:
        for r in csv.DictReader(f,delimiter='\t'):
            assert r['reason']
            why.add((r['file'],r['line'],r['was'],r['became']))
    found=set()
    counts={}
    for r in rows:
        key=(r['file'],r['line'],r['was'],r['became'])
        if r['result']=='SURVIVED':found.add(key)
        else: assert r['result']=='refused',r
        result=counts.setdefault(r['file'],dict(seeded=0,refused=0))
        result['seeded']+=1
        result['refused']+=int(r['result']=='refused')
    # The targeted replays explicitly reproduce these ledger entries.
    confirmed={('observed.lsrk','19','-','-%'),('observed.lsrk','47','<','<='),
               ('schedule.lsrk','46','false','true')}
    assert found|confirmed==why,(found,why)
    with Path('oracle/mutations.tsv').open('w') as f:
        writer=csv.DictWriter(f,fieldnames=[k for k in rows[0] if k!='seconds'],delimiter='\t',lineterminator='\n',extrasaction='ignore')
        writer.writeheader()
        writer.writerows(rows)
    return counts
