"""Summarize Cargo's outer harness only. Subprocess tests also print a summary."""
import csv, re, json
from pathlib import Path

def totals(text):
    counts=[0,0,0]
    for block in re.split(r'(?m)(?=^ +(?:Running [^\n]+\.rs \(|Doc-tests ))',text):
        matches=re.findall(r'(?m)^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',block)
        if matches: counts=[x+int(y) for x,y in zip(counts,matches[-1])]
    return dict(zip(['passed','failed','ignored'],counts))

def failures(text):
    return set(re.findall(r'(?m)^---- (\S+) stdout ----$',text))

def mutations():
    summary={}
    with open('mutation-survivors.tsv') as f:
        known={(r['file'],r['line'],r['change']) for r in csv.DictReader(f,delimiter='\t')}
    for src in sorted(Path().glob('*.lsrk')):
        path=Path('oracle/kmutate')/(src.name+'.tsv')
        with path.open() as f:
            rows=list(csv.DictReader(f,delimiter='\t'))
        assert rows and all(row['file']==src.name for row in rows)
        for r in rows:
            assert src.read_text().splitlines()[int(r['line'])-1].strip()==r['source'].strip(),r
        survived=[r for r in rows if r['result']!='refused']
        open_cases=[(r['line'],r['was'],r['became']) for r in survived
                    if r['result']!='SURVIVED' or (src.name,r['line'],r['was']+' to '+r['became']) not in known]
        summary[src.name]=dict(seeded=len(rows),refused=len(rows)-len(survived),
                                equivalent=len(survived)-len(open_cases),unresolved=open_cases)
    return summary
