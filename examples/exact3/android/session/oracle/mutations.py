import csv,json,os,sys,re,subprocess,tempfile
from pathlib import Path
from replay import tests
work=Path(os.environ['TMPDIR'])
def program(stem,fault=None):
    parts=[Path(stem+'.lsrk')]
    base=Path('vendor/base')
    if stem in ['targets','boot']:
        parts.append(base/'text.lsrk')
    if stem=='session':parts.append(Path('messages.lsrk'))
    if stem=='boot':parts.append(base/'libm/integral.lsrk')
    if stem=='targets':parts.extend([base/'fields.lsrk',base/'number.lsrk'])
    if stem=='delivery':parts.extend([base/'digest.lsrk',*sorted(Path('vendor/delivery').rglob('*.lsrk'))])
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
    return source.expandtabs(2)

def replay(stem,fault=None):
    source=program(stem,fault)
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
        assert data['ok'] and data['passed']>0 and not data['entry_errors']
        assert len(data['entries'])==1 and data['entries'][0]['status']=='complete'
        assert Path(data['entries'][0]['path']).resolve()==p.resolve()
def focused(only=None):
    counts={}
    with Path('oracle/faults.tsv').open() as f:
        for row in csv.DictReader(f,delimiter='\t'):
            stem=row['module']
            if only and stem!=only:continue
            if stem not in counts:
                replay(stem)
                counts[stem]=0
            replay(stem,(row['original'],row['replacement']))
            counts[stem]+=1
            print(stem,row['decision'],'refused',flush=True)
    return counts

def fingerprint(source,compiler):
    import hashlib
    h=hashlib.sha256()
    def add(key,data):
        h.update(key.encode()+b'\0'+hashlib.sha256(data).digest())
    add('pin',compiler.encode())
    add(str(source),source.read_bytes())
    stem=source.stem
    if source.parent==Path('native'):
        files=['oracle/owner.py','oracle/owner.rs','oracle/limited.rs'] if stem=='app' else [
            {'queue':'native/event.lsrk','packet':'native/span.lsrk','registry':'native/fields.lsrk'}[stem],'oracle/persistent.py','oracle/'+stem+'.rs']
        if stem=='packet':files.extend(['oracle/quota.py','oracle/quota.rs'])
        for path in files:add(path,Path(path).read_bytes())
    else:
        # The complete module replay includes all joined vendor code, the
        # generated cases and this module's probes. Plan/Motion are separate
        # libraries and never enter a mutation replay.
        import inspect
        for fn in (program,replay,focused):
            add(fn.__name__,inspect.getsource(fn).encode())
        add('oracle/replay.py',Path('oracle/replay.py').read_bytes())
        add('compiled replay',program(stem).encode())
        for line in Path('oracle/faults.tsv').read_bytes().splitlines():
            if line.split(b'\t')[0]==stem.encode():add('fault',line)
    return h.hexdigest()

def vendor_digest():
    import hashlib
    h=hashlib.sha256()
    for p in sorted(Path('vendor').rglob('*')):
        if p.is_file():h.update(str(p).encode()+b'\0'+hashlib.sha256(p.read_bytes()).digest())
    return h.hexdigest()

def inputs(compiler):
    files=sorted(Path('.').glob('*.lsrk'))+sorted(p for p in Path('native').glob('*.lsrk') if p.stem not in ('fields','event','span'))
    return {str(p):fingerprint(p,compiler) for p in files}

def equivalents(path):
    with Path('mutation-survivors.tsv').open() as f:
        return [{k:row[k] for k in ('file','line','was','became','source')}
                for row in csv.DictReader(f,delimiter='\t') if row['file']==path and row['reason']]

def read_sweep(path,report,digest,compiler):
    with report.open() as f:rows=list(csv.DictReader(f,delimiter='\t'))
    assert 0<len(rows)<=40 and all(x['file']==path and x['result'] in ('refused','SURVIVED') for x in rows),rows
    survivors=[{k:x[k] for k in ('file','line','was','became','source')}
               for x in rows if x['result']=='SURVIVED']
    assert survivors==equivalents(path),(path,survivors)
    stem=Path(path).stem
    return dict(sha256=digest,compiler=compiler,refused=len(rows)-len(survivors),
                focused=focused(stem).get(stem,0),equivalent=survivors,seed=1,sampled=len(rows))

def sweep(run,compiler):
    cache=Path('oracle/mutation-cache.json')
    previous=json.loads(cache.read_text()) if cache.exists() else {}
    records={}
    for path,digest in inputs(compiler).items():
        old=previous.get(path,{})
        if old.get('sha256')==digest and old['compiler']==compiler and old['refused']>=6 and old.get('equivalent',[])==equivalents(path):
            print('reuse',path,digest,flush=True)
            records[path]=old
            continue
        source=Path(path)
        stem=source.stem
        runner='python3 -B oracle/mutations.py replay '+stem
        if source.parent==Path('native'):
            runner='python3 -B oracle/owner.py' if stem=='app' else 'python3 -B oracle/persistent.py '+stem
        fast=runner
        if source.parent!=Path('native'):
            runner='python3 -B oracle/check.py replay'
        elif stem=='packet':
            runner+=' && python3 -B oracle/quota.py'
        report=work/(stem+'.tsv')
        report.unlink(missing_ok=True)
        try:
            run('kmutate',source,'--root','.','--fast',fast,'--run',runner,'--seed','1','--max','40','--jobs','2','--out',report)
        except subprocess.CalledProcessError as error:
            if error.returncode!=1 or not report.exists():raise
        records[path]=read_sweep(path,report,digest,compiler)
    (work/'results').mkdir(exist_ok=True)
    (work/'results'/cache.name).write_text(json.dumps(records,indent=2)+'\n')
    return ({k:v['refused'] for k,v in records.items()},
            {Path(k).stem:v['focused'] for k,v in records.items() if v['focused']},
            {k:v['equivalent'] for k,v in records.items() if v.get('equivalent')})

if __name__=='__main__':
    if sys.argv[1]=='replay':replay(sys.argv[2])
    elif sys.argv[1]=='focused':
        print(json.dumps(focused()))
    else:raise ValueError(sys.argv)
