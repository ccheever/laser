"""Retest source changes that survived the initial sample, including
every possible occurrence where a report omits the operator column."""
import csv
from pathlib import Path
import re

def survivors():
    for file in sorted(Path('oracle/sample').glob('*.tsv')):
        if file.stem in ('journal','owner'): continue
        with file.open() as stream:
            for row in csv.DictReader(stream,delimiter='\t'):
                if row['result']!='SURVIVED': continue
                name=row['file']
                lno=int(row['line'])
                lines=Path(name).read_text().splitlines(True)
                line=lines[lno-1]
                assert line.strip()==row['source'],row
                was=row['was']
                pattern=re.escape(was)
                if was in ['and','or']: pattern=r'\b'+pattern+r'\b'
                sites=list(re.finditer(pattern,line))
                assert sites
                for m in sites:
                    new=line[:m.start()]+row['became']+line[m.end():]
                    yield name,lno,line,new

def trials():
    """One private test and one changed body per fault. They run together
    so each refusal must be a test failure in a complete Laser report."""
    targets={
        ('terminal_reload.lsrk',120):'incomplete_modal',
        ('data.lsrk',102):'book_gates',
        ('data.lsrk',112):'book_gates',
        ('data.lsrk',113):'book_gates',
        ('data.lsrk',134):'book_gates',
        ('delivered.lsrk',102):'commit_gate',
        ('guards.lsrk',62):'guard_span',
    }
    cases=Path('oracle/private.lsrk').read_text()
    suite=''
    names=[]
    for i,(name,line,old,new) in enumerate(survivors()):
        case=targets[name,line]
        source=Path(name).read_text()
        target='test_cp_data_'+case
        test,=re.findall(r'^pub fn '+target+r'\([^\n]*(?:\n\t[^\n]*)*',cases,re.M)
        method,=[block for block in re.findall(r'^(?:pub )?fn [^\n]*(?:\n\t[^\n]*)*',source,re.M)
                 if old.rstrip() in block]
        func=re.search(r'fn (\w+)\(',method)[1]
        assert func+'(' in test
        mutant=f'cp_data_changed_{i}'
        method=method.replace(old.rstrip(),new.rstrip()).replace(func+'(',mutant+'(')
        test=test.replace(func+'(',mutant+'(').replace(target,f'test_cp_data_change_{i}')
        names.append([name,line,old.strip(),new.strip()])
        suite+='\n'+method+'\n'+test+'\n'
    return suite,names
