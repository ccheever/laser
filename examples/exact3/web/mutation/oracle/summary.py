"""Summarize independent checks without treating an attempted integration as a pass."""
from pathlib import Path
import collections,csv,json,os,re

def calls(folder):
    counts=collections.Counter()
    cases=set()
    for row in (folder/'calls.tsv').read_text().splitlines():
        name,op=row.split('\t')
        cases.add(name)
        counts[op]+=1
    assert {'actions','walk','slots','declare','emit','runtime','gate','host_emit','request'}<=counts.keys()
    return dict(completed=counts,cases=sorted(cases))

def sample(work):
    root=work/'audit'
    known=set()
    for entry in csv.DictReader(open('mutation-survivors.tsv'),delimiter='\t'):
        known.add(tuple(entry[k] for k in ('file','line','was','became')))
    totals={}
    for p in map(Path,Path('order').read_text().splitlines()):
        if p.parts[0]=='vendor' or 'fn ' not in p.read_text(): continue
        rows=list(csv.DictReader((root/(p.stem+'.tsv')).open(),delimiter='\t'))
        assert len(rows)==5
        counts=collections.Counter(x['result'] for x in rows)
        for x in rows:
            if x['result']!='refused':
                key=tuple(x[k] for k in ('file','line','was','became'))
                assert key in known and x['result']=='SURVIVED',key
        totals[str(p)]=counts
    return dict(command="kmutate FILE --root . --seed 1 --max 5 --out TSV --run 'python3 -B oracle/mutants.py'",files=totals)

def suite_log(work,folder):
    import compare_suites
    results=json.loads((folder/'linked-full.json').read_text())
    data={'linked':results,'comparison':json.loads((work/'comparison.json').read_text())}
    # Reparse saved logs too, in case an older runner counted nested tests.
    from suites import totals
    for group,counts in results.items():
        counts.update(totals((folder/('linked-'+group+'.log')).read_text()))
        if group not in data['comparison']: continue
        item=data['comparison'][group]
        for engine in ('linked','stock'):
            item['rust' if engine=='stock' else engine]=compare_suites.collect((folder if engine=='linked' else work)/(engine+'-'+group+'.log'))
        rust=set(item['rust']['failures'])
        linked=set(item['linked']['failures'])
        item.update(linked_only=sorted(linked-rust),stock_only=sorted(rust-linked))
        assert all(len(stats['failures'])==stats['failed'] for stats in (item['linked'],item['rust']))
    sections=[]
    for name in ['linked-dependent','stock-dependent','linked-web','stock-web']:
        path=(folder if name.startswith('linked') else work)/(name+'.log')
        if path.exists():
            sections.append(name+'\n'+compare_suites.diagnostic(path))
    if work!=folder:
        data['prior_attempt']={group:totals((work/('linked-'+group+'.log')).read_text()) for group in results}
        sections.append('Earlier adapter trial, before raw action decoding, graph traversal and slot writes')
        for group in results: sections.append(compare_suites.diagnostic(work/('linked-'+group+'.log')))
    if (work/'dep-retry.log').exists():
        data['directory_retry']=compare_suites.collect(work/'dep-retry.log')
        sections.append((work/'dep-retry.log').read_text())
    Path('oracle/integration-output.txt').write_text('\n\n'.join(sections))
    return data

def schedules(log):
    """Hash the complete ordered reports, dropping only elapsed times."""
    import hashlib
    digest=hashlib.sha256()
    failures={}
    rows=checkpoints=batches=0
    first=None
    for line in log.open():
        if not line.startswith('{"schedules":'):continue
        obj=json.loads(line)
        obj.pop('ms',None)
        batches+=1
        rows+=obj['schedules']
        checkpoints+=obj['checkpoints']
        canonical=lambda x:json.dumps(x,sort_keys=True,separators=(',',':')).encode()
        digest.update(canonical(obj)+b'\n')
        for error in obj['failures']:
            if first is None:first=error
            name=error['name']
            assert name not in failures
            failures[name]=hashlib.sha256(canonical(error)).hexdigest()
    record=dict(batches=batches,schedules=rows,checkpoints=checkpoints,reported_failures=len(failures),
                sha256=digest.hexdigest(),first=first)
    return record,failures

def hourly(folder,work):
    out={}
    errors=[]
    for key,parent,label in [('adapter',folder,'hourly'),('rust',work,'stock-hourly')]:
        meta=json.loads((parent/(label+'.json')).read_text())
        log=parent/(label+'.log')
        rows,faults=schedules(log)
        meta.update(rows)
        out[key]=meta
        errors.append(faults)
    left,right=errors
    # Keep the failure list from the original libtest output, including
    # failures that occurred before a hostless report could be generated.
    with Path('oracle/integration-output.txt').open('a') as output:
        for label,parent in [('hourly',folder),('stock-hourly',work)]:
            text=(parent/(label+'.log')).read_text()
            if 'panicked at web/tests/saves.rs:' in text:
                output.write('\n'+label+'\n'+text[text.rindex('panicked at web/tests/saves.rs:'):])
    out['same_ordered_reports']=out['rust']['sha256']==out['adapter']['sha256']
    out['only_linked']=sorted(left.keys()-right.keys())
    out['only_rust']=sorted(right.keys()-left.keys())
    out['different_failure']=sorted(name for name in left.keys() & right.keys() if left[name]!=right[name])
    return out
