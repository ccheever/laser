import csv,json,os,sys,re,subprocess,tempfile
from pathlib import Path
from replay import tests
work=Path(os.environ['TMPDIR'])
def replay(stem,fault=None):
    parts=[Path(stem+'.lsrk')]
    base=Path('vendor/base')
    if stem in ['targets','boot']:
        parts.append(base/'text.lsrk')
    if stem=='session':parts.append(Path('messages.lsrk'))
    if stem=='boot':parts.append(base/'libm/integral.lsrk')
    if stem=='targets':parts.extend([base/'fields.lsrk',base/'number.lsrk'])
    if stem=='delivery':parts.extend([base/'digest.lsrk',*Path('vendor/delivery').rglob('*.lsrk')])
    body=parts[0].read_text()
    if fault:
        before,after=fault
        assert body.count(before)==1 and before!=after,(stem,before)
        body=body.replace(before,after)
    source='\n'.join([body]+[p.read_text() for p in parts[1:]])
    source=re.sub('^from .*$', '',source,flags=re.M)
    blocks=re.split('^// (\\w+)\n',Path('oracle/probes.lsrk').read_text(),flags=re.M)
    source+='\n'+dict(zip(blocks[1::2],blocks[2::2])).get(stem,'')
    kinds=dict(boot=['measure'],jni=['signed'],handles=['kind','borrow'],session=['viewport','input','settle'],scrub=['scrub'],ranges=['range'],targets=['targets'],control=['control'],delivery=['hex','release'],gestures=['haptic','slop'])
    if stem in kinds:source+='\n'+'\n'.join(tests(kinds[stem]))
    with tempfile.TemporaryDirectory(dir=work) as directory:
        p=Path(directory)/'mutation.lsrk'
        p.write_text(source.expandtabs(2))
        result=subprocess.run([os.environ['LASER'],'test',str(p),'--json'],capture_output=True,text=True)
        if fault:
            data=json.loads(result.stdout)
            assert result.returncode==1 and not data['ok'] and data['failed']>0 and not data['entry_errors'] and not data['fuel_exhausted'],(stem,fault,result.stdout[:300])
            return
        if result.returncode:print(result.stdout[-550:],result.stderr[-550:]);sys.exit(1)
        data=json.loads(result.stdout)
        assert data['ok'] and data['passed']>0
def focused():
    counts={}
    with Path('oracle/faults.tsv').open() as f:
        for row in csv.DictReader(f,delimiter='\t'):
            stem=row['module']
            if stem not in counts:
                replay(stem)
                counts[stem]=0
            replay(stem,(row['original'],row['replacement']))
            counts[stem]+=1
            print(stem,row['decision'],'refused',flush=True)
    return counts

def sweep(run):
    result={}
    for source in sorted(Path('.').glob('*.lsrk'))+[Path('native/app.lsrk')]:
        stem=source.stem
        runner='python3 -B oracle/owner.py' if stem=='app' else 'python3 -B oracle/mutations.py replay '+stem
        report=work/(stem+'.tsv')
        run('kmutate',source,'--root','.','--run',runner,'--seed','1','--max','6','--out',report)
        with report.open() as f:
            rows=list(csv.DictReader(f,delimiter='\t'))
        assert len(rows)==6 and all(x['result']=='refused' for x in rows),rows
        result[str(source)]=len(rows)
    return result

if __name__=='__main__':
    if sys.argv[1]=='replay':replay(sys.argv[2])
    elif sys.argv[1]=='focused':
        print(json.dumps(focused()))
    else:print(sweep(lambda *cmd:subprocess.run(cmd,check=True)))
