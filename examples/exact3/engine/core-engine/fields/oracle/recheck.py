"""Retest every occurrence of each surviving kmutate replacement."""
import csv
import os
from pathlib import Path
import re
import subprocess
import sys
import carried_tests, site_tests, publication_tests, join


def run(group,output):
    root=Path('oracle')
    rows=list(csv.reader((root/'vectors.tsv').open(),delimiter='\t'))
    if group=='publication':
        original=join.join('publication_helpers')
        tests=publication_tests.generate(rows)
    elif group=='sites':
        original=join.sites
        tests=site_tests.generate([r for r in rows if r[0] in ('site','sha')])
    else:
        tests,_=carried_tests.group_cases(rows,group)
        original=carried_tests.source(group)
    path=Path(os.environ['TMPDIR'])/(group+'_retest.lsrk')
    def test(code):
        path.write_text(code+tests)
        result=subprocess.run([os.environ['LASER'],'test',path],capture_output=True,text=True)
        log=result.stdout+result.stderr
        if not result.returncode:
            assert '3-arm parity' in log
            return 'accepted'
        if 'FAIL test_ce_' in log: return 'refused'
        raise RuntimeError(log[-1200:])
    assert test(original)=='accepted'
    def denied(code):
        # Simulate the allocator refusing the first temporary row. The
        # in-place fallback must independently pass the full replay.
        guard='if not ts.push(0) or not ks.push(0): return false'
        assert code.count(guard)==1
        return code.replace(guard, 'if j==0: return false\n\t\t'+guard)
    if group=='publication':
        assert test(denied(original))=='accepted'

    for trial in csv.DictReader((root/'mutations'/(group+'.tsv')).open(),delimiter='\t'):
        if trial['result']!='SURVIVED': continue
        filename=trial['file']
        source=Path(filename).read_text()
        rows=source.splitlines(True)
        line=int(trial['line'])-1
        row=rows[line]
        assert row.strip()==trial['source']
        old,new=trial['was'],trial['became']
        pattern=re.escape(old)
        if old in ('and','or'): pattern=r'\b'+pattern+r'\b'
        matches=list(re.finditer(pattern,row))
        assert matches and original.count(source)==1
        for m in matches:
            rows[line]=row[:m.start()]+new+row[m.end():]
            changed=original.replace(source,''.join(rows))
            result=test(changed)
            if group=='publication' and result=='accepted':
                result=test(denied(changed))
                if result=='refused': print('caught under temporary row refusal',line+1,flush=True)
            print(filename,line+1,m.start()+1,old,new,result,sep='\t',file=output,flush=True)
            print(filename,line+1,m.start()+1,result,flush=True)
            assert (result=='accepted')==((filename,str(line+1),str(m.start()+1)) in equivalents)


equivalents={(r['file'],r['line'],r['column']) for r in csv.DictReader(open('mutation-survivors.tsv'),delimiter='\t')}
for group in sys.argv[1:]:
    with open('oracle/mutations/'+group+'.retest.tsv','w') as output:
        print('file\tline\tcolumn\twas\tbecame\tresult',file=output)
        run(group,output)
