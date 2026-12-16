from collections import Counter
import re,csv,hashlib,os,subprocess,sys
from pathlib import Path as P

def verify(src):
    # Rebuild deterministic changes in one test graph. Each private
    # clone has the same inputs as its unchanged control.
    changes=[
        ('selection.lsrk','if names[i]!=active: continue','if names[i]==active: continue'),
        ('flight.lsrk','revision:,count:n)', 'revision:,count:0)'),
        ('reader.lsrk','return value==0','return value!=0'),
        ('cursor.lsrk','cursor[0]=outlet','cursor[0]=0'),
        ('mounts.lsrk','if not available: return 1','if not available: return 0'),
        ('visits.lsrk','or start>end-2','or start>=end-2'),
        ('actions.lsrk','if intent==2','if intent==1'),
        ('names.lsrk','ends[count]=start+name.len','ends[count]=start'),
        ('covered.lsrk','if node==0: continue','if node!=0: continue'),
        ('cache.lsrk','return 3+moved.len','return 2+moved.len'),
        ('routing.lsrk','row[0]=ordinal','row[0]=0'),
        ('navigation.lsrk','if phase==3 and ok','if phase==3 and not ok'),
        ('dialogs.lsrk','if not accepted: return 0','if accepted: return 0'),
        ('guards.lsrk','if (flags&8)!=0','if (flags&8)==0'),
        ('diagnostic.lsrk','return held','return 0'),
    ]
    for file,before,after in changes:
        body=re.sub('^from .*\n','',P(file).read_text(),flags=re.M)
        assert body.count(before)==1 and body in src
        yield file,src.replace(body,body.replace(before,after))

    boundary='if visit>=4294967294: return 4294967295'
    assert src.count(boundary)==1
    yield 'audit_m1.lsrk',src.replace(boundary,boundary.replace('7294','7293'))

    rule='if detail==back: skip=front'
    assert src.count(rule)==1
    yield 'audit_m6.lsrk',src.replace(rule,'if detail==back: skip=0')

    # Keep the lead's providers unchanged. Bypass each new call at the
    # consumer, including successful no-op reads and an unchecked receipt.
    bypasses={
        'ce_visit_bind': 'if true: return false',
        'ce_visit_read': 'if false: return false',
        'ce_fence_store': 'if false: return false',
        'ce_fence_read': 'if false: return false',
        'ce_cover_save': 'if true: return 3',
        'ce_cover_load': 'let n: u32=0',
        'ce_cover_forget': 'cache.count=0',
        'ce_command_ack': 'let n=batch.count',
    }
    for name,replacement in bypasses.items():
        line,=[l for l in src[src.index('fn ce_routes_covered('):].splitlines() if name+'(' in l and 'fn ' not in l]
        yield name+'.lsrk', src.replace(line,line[:len(line)-len(line.lstrip())]+replacement)

def digest(path):
    return hashlib.sha256(P(path).read_bytes()).hexdigest()

pins=P('oracle/sweep-pins.tsv')

def load_pins():
    with pins.open() as stream:
        return {r['file']:r for r in csv.DictReader(stream,delimiter='\t')}

def inputs(file,compiler,prior=False):
    # Bind the named implementation's own fixtures. A sweep run with an
    # older compiler remains evidence only for that pin.
    name=P(file).stem
    fixtures={
        'covered':['coverage.jsonl','captured.json','cases.py','replay.lsrk'],
        'cache':['tests.lsrk'],
        'packet':['packet_cases.lsrk','packet_probe.rs'],
        'spelling':['spelling_cases.lsrk'],
        'routing':['routing_test.lsrk','captured.json','cases.py','replay.lsrk'],
        'visits':['visits_test.lsrk','book.rs'],
        'reader':['reader_test.lsrk','reader.rs'],
    }
    paths=[P(file)]+[P('oracle',f) for f in fixtures.get(name,[name+'_test.lsrk'])]
    files={p:digest(p) for p in paths}
    files.update({p:digest(p) for p in P('vendor').rglob('*') if p.is_file()
                  and not (prior and p.parts[1]=='core-route')})
    if prior:
        # The canonical provider was never joined into a mutation graph.
        # Reproduce the original all-vendor key for the retained runs only.
        with P('oracle/prior-canonical.tsv').open() as stream:
            for path,sha in csv.reader(stream,delimiter='\t'):
                assert path.startswith('vendor/core-route/')
                files[P(path)]=sha
    return key(compiler,files)

def key(compiler,files):
    h=hashlib.sha256(compiler.encode('ascii'))
    for p,sha in sorted(files.items()):
        h.update(b'\0'+p.as_posix().encode()+b'\0'+sha.encode('ascii'))
    return h.hexdigest()

def graph(file,compiler):
    # Include the runner, vector generator, every imported source and
    # fallback suite. Refreshing a different Cargo dependency alone
    # does not change the K code a sweep runs.
    paths={P('oracle',s) for s in ('mutations.sh','mutate.py','providers.py','cases.py','check.py')}
    if file not in ('packet.lsrk','reader.lsrk','visits.lsrk','spelling.lsrk'):
        paths.update([P('check.sh'),P('join.list'),P('../types.lsrk')])
        paths.update(P(f) for f in P('join.list').read_text().splitlines())
        paths.update(P('../shared',f+'.lsrk') for f in ['commands','visit_store','shown'])
        paths.update(P('oracle').glob('*_test.lsrk'))
        paths.update(P('oracle',s) for s in ['tests.lsrk','links.lsrk','replay.lsrk','coverage.jsonl','captured.json'])
    if file in ('visits.lsrk','reader.lsrk'):
        paths.update([P('../types.lsrk'),P('../shared/visit_store.lsrk'),P('routing.lsrk')] if file=='visits.lsrk'
                     else [P('../types.lsrk'),P('../shared/shown.lsrk'),P('cache.lsrk'),P('reader_row.lsrk')])
    return key(compiler,{p:digest(p) for p in paths})

def record(files,compiler):
    rows=load_pins() if pins.exists() else {}
    for file in files:
        result=P('oracle',P(file).stem+'.tsv')
        rows[file]=dict(file=file,compiler=compiler,source=digest(file),sweep=digest(result),inputs=inputs(file,compiler),runner=graph(file,compiler))
    with pins.open('w') as stream:
        writer=csv.DictWriter(stream,['file','compiler','source','sweep','inputs','runner'],delimiter='\t',lineterminator='\n')
        writer.writeheader()
        writer.writerows(rows[file] for file in sorted(rows))

def results():
    records=load_pins()
    summary={}
    with open('mutation-survivors.tsv') as stream:
        known=Counter((r['file'],r['line'],r['change']) for r in csv.DictReader(stream,delimiter='\t'))
    for file in P('join.list').read_text().splitlines()+['packet.lsrk','spelling.lsrk']:
        if file in ('flight_row.lsrk','reader_row.lsrk'): continue  # declarations only
        path=P('oracle',P(file).stem+'.tsv')
        with path.open() as stream:
            rows=list(csv.DictReader(stream,delimiter='\t'))
        assert rows and all(r['file']==file for r in rows)
        lines=P(file).read_text().splitlines()
        for row in rows:
            assert lines[int(row['line'])-1].strip()==row['source'].strip(),row
            if row['result']=='refused':continue
            key=(file,row['line'],row['was']+' to '+row['became'])
            assert row['result'].lower()=='survived' and known[key]>0,row
            known[key]-=1
        saved=records.pop(file)
        assert saved['source']==digest(file) and saved['sweep']==digest(path),file
        assert re.fullmatch('[a-f0-9]{40}',saved['compiler'])
        runner=saved['runner']
        prior=runner=='retained'
        if not prior: assert runner==graph(file,saved['compiler']),file
        assert saved['compiler']==(os.environ.get('K_PIN') or os.environ['LASER_PIN']),file
        assert saved['inputs']==inputs(file,saved['compiler'],prior),file
        summary[file]=dict(runner=runner,inputs_sha256=saved['inputs'],compiler=saved['compiler'],seeded=len(rows),
            refused=sum(r['result']=='refused' for r in rows),sha256=saved['source'],sweep_sha256=saved['sweep'])
    assert not records
    assert not +known
    return summary


if __name__=='__main__':
    pin=os.environ.get('K_PIN') or os.environ['LASER_PIN']
    assert pin in subprocess.check_output([os.environ['LASER'],'--version'],text=True)
    record(sys.argv[1:],pin)
