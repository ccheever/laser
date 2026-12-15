"""Prune unrelated vector batches and irrelevant functions for each mutant."""
import os,re,subprocess,sys,pathlib
from pathlib import Path
S=Path(os.environ["LANE_ROOT"])/'scratch'
tests=(S/'test.lsrk').read_text()
cases=Path('oracle/mutations.tsv').read_text().splitlines()
fail=[]
for i,line in enumerate(cases):
    name,src,dst,tag=line.split('\t')
    if sys.argv[1:] and str(i+1) not in sys.argv[1:]:continue
    body=Path(name+'.lsrk').read_text()
    assert src in body,(name,src)
    candidate=tests.replace(body,body.replace(src,dst,1),1)
    assert candidate!=tests
    # Retain the whole dispatch, but keep only the relevant oracle batches.
    candidate=re.sub(r'(?ms)^pub fn test_gr_(?!'+tag+r'_).*?(?=^pub fn test_gr_|\Z)','',candidate)
    p=S/f'mut{i+1}.lsrk'
    p.write_text(candidate)
    result=subprocess.run([os.environ['LASER'],'test',str(p),'--target=native64'],capture_output=True,text=True)
    log=result.stdout+result.stderr
    (S/f'mut{i+1}.log').write_text(log)
    hit=re.search('FAIL test_gr_'+tag+r'_\d+.*',log)
    if not hit or result.returncode==0:fail.append(i+1)
    print(i+1,tag,hit[0][:140] if hit else log[:200],flush=True)
if fail:sys.exit('mutations not rejected by assertions '+str(fail))
