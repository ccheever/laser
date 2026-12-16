"""Seed a changed answer for each of the writer families."""
import os, re, json, subprocess as sp, csv, hashlib
from pathlib import Path as P

SEEDS=[
    ('options[1]=22','options[1]=21','compression_'),
    ('if tag==6: return 410','if tag==6: return 411','assets'),
    ('or b==36','or b==35','module_'),
    ('if close: return -8','if close: return -7','template_'),
    ('or css>1','or css>=1','head_'),
    ('b"Accept"','b"Expect"','plan_'),
    ('b"remote-surface"','b"remote-surfacc"','tag_'),
    ('if fresh or (left','if false or (left','css_'),
    ('b".x3s-"','b".x3a-"','hoist_'),
    ('b"exact-sdui/"','b"wrong-sdui/"','files_')
]

TEST_FLAGS=['--json','--pilot-fuel','200000000','--native-timeout-ms','3600000']

def complete(report,path):
    assert report['test_report_version']==2 and not report['entry_errors']
    entry,=report['entries']
    assert P(entry['path']).resolve()==path.resolve() and entry['status']=='complete'
    assert entry['tests'] and all(t['status'] in ('passed','failed') for t in entry['tests'])

def seeded(d,laser):
    src=(d/'replay.lsrk').read_text()
    for a,b,_ in SEEDS:
        assert a in src,a
        src=src.replace(a,b,1)
    f=d/'seeded.lsrk'
    f.write_text(src)
    p=sp.run([laser,'test',f,*TEST_FLAGS],stdout=sp.PIPE,text=True)
    r=json.loads(p.stdout)
    complete(r,f)
    assert p.returncode==1 and not r['ok'] and not r['fuel_exhausted']
    names=[f['test'] for f in r['failures']]
    for _,_,prefix in SEEDS:
        assert any(name.startswith('test_web_surfaces_'+prefix) for name in names),(prefix,names)
    return dict(command='laser test seeded.lsrk '+' '.join(TEST_FLAGS),combined_edits=len(SEEDS),failed=r['failed'])

def probe(d,laser,content):
    tests=re.findall(r'^pub fn (test_web_\w+)\(\) -> bool:',content,re.M)
    assert tests
    f=d/'probe.lsrk'
    f.write_text(content.replace('pub fn test_web_', '@export_abi\npub fn test_web_'))
    lib=d/'libprobe.a'
    sp.run([laser,'build',f,'--dev','--lean','--force-all-checks','--static-lib',lib,'--emit-abi',d/'abi'],check=True)
    lines=['#include "abi/probe.h"','int main(void) { bool ok;']
    lines.extend('if(laser_'+name+'(&ok)!=0 || !ok) return 1;' for name in tests)
    (d/'run.c').write_text('\n'.join(lines)+'\nreturn 0;}\n')
    sp.run(['cc','-std=c11',d/'run.c',lib,'-lm','-o',d/'run'],check=True)
    # The C replay normally takes milliseconds. Removing the only update
    # of a loop index can make it spin forever, before laser test starts.
    try:
        sp.run([d/'run'],timeout=15,check=True)
    except sp.TimeoutExpired:
        import difflib
        if 'SURFACES_WEB' in os.environ:
            original=P(os.environ['SURFACES_WEB'])/'surfaces'
            with (d.parent/'replay-timeouts.log').open('a') as log:
                for file in sorted(P('.').glob('*.lsrk')):
                    log.writelines(difflib.unified_diff(
                        (original/file).read_text().splitlines(True),
                        file.read_text().splitlines(True),fromfile=file.name,tofile=file.name,n=0))
        raise

def complete_files():
    with P('coverage.csv').open() as f:
        return {name for row in csv.DictReader(f) if row['status']=='complete'
                for name in row['k_paths'].split()}

SHARED=('../types.lsrk','../chunks/chunk_policy.lsrk','../sanitize/sanitize.lsrk','../oracle/join.py','../oracle/owners.py')

def file_fingerprint(name):
    # A sweep holds while the swept K text, the K it joins from outside the
    # group, the build script and the compiler pin are unchanged. The tests
    # and vectors only grow; each check replays all of them (counts in
    # evidence.json), so a lost vector shows there, not here.
    h=hashlib.sha256()
    for key in ('K_PIN','EXACT3_PIN'):
        h.update(os.environ[key].encode()+b'\0')
    files=[P(name),P('check.sh'),P('order')]
    for root in ('vendor','linked'):
        files.extend(p for p in P(root).rglob('*') if p.is_file() and '__pycache__' not in p.parts)
    files.extend(map(P,SHARED))
    for path in sorted(files):
        h.update(str(path).encode()+b'\0'+hashlib.sha256(path.read_bytes()).digest())
    return h.hexdigest()

def fingerprint():
    # Hash the complete test graph, not just the file receiving the fault.
    h=hashlib.sha256()
    for key in ('K_PIN','EXACT3_PIN'):
        h.update(os.environ[key].encode()+b'\0')
    files=[P('check.sh'),P('order'),*P('.').glob('*.lsrk')]
    for root in ('oracle','vendor','linked'):
        files.extend(p for p in P(root).rglob('*') if p.is_file() and '__pycache__' not in p.parts)
    files.extend(map(P,SHARED))
    for path in sorted(files):
        h.update(str(path).encode()+b'\0'+hashlib.sha256(path.read_bytes()).digest())
    return h.hexdigest()

def campaign(d,mode,requested):
    identity=fingerprint()
    audit=mode=='audit'
    selected=complete_files() if audit else {p.name for p in P('.').glob('*.lsrk')}
    if requested:
        assert set(requested)<={p.name for p in P(".").glob("*.lsrk")}
        selected=set(requested)
    assert selected and all(P(p).is_file() for p in selected)
    limits=['--max','40' if audit else '5']
    env=dict(os.environ,SURFACES_WEB=str(P('..').resolve()))
    cmd='./check.sh mutant'
    if env.get('SURFACES_TEST_ENV'): cmd='. "$SURFACES_TEST_ENV" && '+cmd
    (d/'replay-timeouts.log').unlink(missing_ok=True)
    paths=[]
    for name in sorted(selected):
        file=P(name)
        path=d/(file.stem+'-faults.tsv')
        path.unlink(missing_ok=True)
        p=sp.run(['kmutate',file,'--root','.','--jobs','1','--timeout','3600',*limits,'--fast',cmd.replace('check.sh mutant','check.sh probe'),'--run',cmd,'--out',path],env=env)
        paths.append((file,path,p.returncode))
    assert identity==fingerprint(), "inputs changed during campaign"
    report(d,paths,mode,requested)

def report(d,paths,mode,requested):
    counts={}
    survivors=[]
    for file,path,code in paths:
        with path.open() as f: rows=list(csv.DictReader(f,delimiter='\t'))
        assert rows and all(r['file']==file.name for r in rows) and code==int(any(r['result']!='refused' for r in rows))
        counts[file.name]=dict(seeded=len(rows),refused=sum(r['result']=='refused' for r in rows))
        survivors.extend(r for r in rows if r['result']!='refused')
    if mode=='audit': assert set(counts)==(set(requested) or complete_files())
    result=dict(input_sha256=fingerprint(),file_inputs={f.name:file_fingerprint(f.name) for f,_,_ in paths},compiler=os.environ['K_PIN'],command=' '.join(['./check.sh',mode,*requested]),files=counts,survivors=survivors)
    (d/('audit.json' if mode=='audit' else 'mutations.json')).write_text(json.dumps(result,indent=2)+'\n')
    print(result)
    for row in survivors:
        key=f"{row['file']}\t{row['line']}\t{row['was']} to {row['became']}\t"
        assert row['result']=='SURVIVED' and key in P('mutation-survivors.tsv').read_text(),row

def verify_record(path):
    record=json.loads(path.read_text())
    assert record['compiler']==os.environ['K_PIN'], f"{path}: different compiler pin"
    if 'file_inputs' in record:
        assert set(record['file_inputs'])==set(record['files']), f"{path}: files without input hashes"
        for name,digest in record['file_inputs'].items():
            assert digest==file_fingerprint(name), f"{path}: inputs of {name} changed"
    else:
        assert record['input_sha256']==fingerprint(), f"{path}: mutation inputs changed"
    assert record['files']
    for name,counts in record['files'].items():
        live=[row for row in record['survivors'] if row['file']==name]
        assert counts['seeded']>0 and counts['refused']+len(live)==counts['seeded']
        for row in live:
            key=f"{name}\t{row['line']}\t{row['was']} to {row['became']}\t"
            assert row['result']=='SURVIVED' and key in P('mutation-survivors.tsv').read_text(),row
    print(path,record.get('file_inputs',record['input_sha256']),record['files'])
