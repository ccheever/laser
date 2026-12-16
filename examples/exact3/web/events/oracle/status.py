"""Summarize Cargo's outer harness only. Subprocess tests also print a summary."""
import csv, os, re, json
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
    from sweep import records,hash_file
    inputs=json.loads(records.read_text())
    summary={}
    with open('mutation-survivors.tsv') as f:
        known={(r['file'],r['line'],r['change']) for r in csv.DictReader(f,delimiter='\t')}
    for src in sorted(Path().glob('*.lsrk')):
        path=Path('oracle/kmutate')/(src.name+'.tsv')
        entry=inputs[src.name]
        assert entry['compiler_pin']==os.environ['K_PIN'],src
        assert entry['tsv_sha256']==hash_file(path),src
        with path.open() as f:
            rows=list(csv.DictReader(f,delimiter='\t'))
        assert rows and all(row['file']==src.name for row in rows)
        for r in rows:
            assert src.read_text().splitlines()[int(r['line'])-1].strip()==r['source'].strip(),r
        survived=[r for r in rows if r['result']!='refused']
        open_cases=[(r['line'],r['was'],r['became']) for r in survived
                    if r['result']!='SURVIVED' or (src.name,r['line'],r['was']+' to '+r['became']) not in known]
        summary[src.name]=dict(**entry,seeded=len(rows),refused=len(rows)-len(survived),
                                equivalent=len(survived)-len(open_cases),unresolved=open_cases)
    return summary

def assigned_messages(report):
    """Compare exact publication and byte-budget diagnostics, ignoring thread order."""
    control=report.get('controls',{}).get('assigned')
    if control is None:
        return
    def messages(path):
        lines=Path(path).read_text().splitlines()
        return sorted(s for s in lines if 'publication changed;' in s or s.startswith('draft.raw = '))
    actual=messages(report['rung3']['assigned']['output'])
    expected=messages(control['output'])
    control['publication_lines']=sum('publication changed;' in s for s in actual)
    control['draft_lines']=[s for s in actual if s.startswith('draft.raw = ')]
    control['same_messages']=bool(actual) and actual==expected


def compare_failures(report):
    """Keep raw failures. Only matching named stock failures can be discounted."""
    failed=[]
    for name,linked in report['rung3'].items():
        control=report.get('controls',{}).get(name)
        if not linked['exit'] and not linked['failed'] and linked['passed'] and not control:
            continue
        matches=(control and linked['passed'] and linked['failed'] and
                 linked['exit']==control['exit']==101 and
                 linked['failed']==control['failed']==len(control['linked_failures']) and
                 control['linked_failures']==control['stock_failures'] and
                 not control['site_difference'] and
                 (name!='assigned' or control['same_messages']))
        if not matches:
            failed.append(name)
    return failed
