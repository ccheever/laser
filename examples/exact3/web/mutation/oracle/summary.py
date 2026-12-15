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

def suite_log(work):
    import compare_suites
    results=json.loads((work/'linked-full.json').read_text())
    data={'linked':results,'comparison':json.loads((work/'comparison.json').read_text())}
    # Reparse saved logs too, in case an older runner counted nested tests.
    from suites import totals
    for group,counts in results.items():
        counts.update(totals((work/('linked-'+group+'.log')).read_text()))
        if group not in data['comparison']: continue
        item=data['comparison'][group]
        for engine in ('linked','stock'):
            item['rust' if engine=='stock' else engine]=compare_suites.collect(work/(engine+'-'+group+'.log'))
        rust=set(item['rust']['failures'])
        linked=set(item['linked']['failures'])
        item.update(linked_only=sorted(linked-rust),stock_only=sorted(rust-linked))
        assert all(len(stats['failures'])==stats['failed'] for stats in (item['linked'],item['rust']))
    sections=[]
    for name in ['linked-dependent','stock-dependent','linked-web','stock-web']:
        path=work/(name+'.log')
        if path.exists():
            sections.append(name+'\n'+compare_suites.diagnostic(path))
    if (work/'dep-retry.log').exists():
        data['directory_retry']=compare_suites.collect(work/'dep-retry.log')
        sections.append((work/'dep-retry.log').read_text())
    Path('oracle/integration-output.txt').write_text('\n\n'.join(sections))
    return data
