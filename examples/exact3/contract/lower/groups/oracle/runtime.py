import os,subprocess,shutil,re
from tree import root,stage,work,overlay
from adapter.install import install,link
from pathlib import Path
here=Path(__file__).parent
def cargo(label,package,run=None,extra=()):
    args=['cargo','test','--offline','--locked','-p',package,*extra]
    if run:out=run(label,*args,cwd=overlay)
    else:
        with (work/(label+'.log')).open('w') as f:subprocess.run(args,cwd=overlay,stdout=f,stderr=subprocess.STDOUT,check=True)
        out=(work/(label+'.log')).read_text()
    totals=[sum(map(int,c)) for c in zip(*re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',out))]
    assert totals and totals[0] and not totals[1],totals
    print(label,totals,flush=True)
    return totals
def harvest(run=None):
    src=stage()
    install(src,True)
    log=work/'inputs'
    if log.exists():shutil.rmtree(log)
    log.mkdir()
    os.environ['GROUP_HARVEST']=str(log)
    totals=cargo('collect','contract-lower',run)
    del os.environ['GROUP_HARVEST']
    lines=set()
    for f in log.glob('*.rows'):lines.update(f.read_text().splitlines())
    assert lines
    return totals,"\n".join((s+"-" if s.endswith(" ") else s) for s in sorted(lines))+"\n"
if __name__=='__main__':
    _,rows=harvest()
    (work/'cases.tsv').write_text(rows)

def integrate(run=None):
    src=stage()
    install(src)
    link(work,overlay)
    result={}
    for name in ['contract-lower','exact-core-eval']:
        trace=work/(name+'.trace')
        trace.unlink(missing_ok=True)
        os.environ['GROUP_TRACE']=str(trace)
        totals=cargo(name,name,run)
        from collections import Counter
        result[name]=dict(totals=totals,hits=dict(sorted(Counter(trace.read_bytes()).items())) if trace.exists() else {})
    del os.environ['GROUP_TRACE']
    assert result['contract-lower']['hits']
    return result

def differential(run=None):
    folder=work/'proofs'
    if folder.exists():shutil.rmtree(folder)
    folder.mkdir()
    answers=[]
    for harvest in [True,False]:
        src=stage()
        install(src,harvest,True)
        if not harvest:
            link(work,overlay)
            trace=work/'compare.trace'
            trace.unlink(missing_ok=True)
            os.environ['GROUP_TRACE']=str(trace)
        label='expected' if harvest else 'actual'
        path=work/(label+'.txt')
        path.unlink(missing_ok=True)
        os.environ['GROUP_SEMANTIC']=str(path)
        os.environ['GROUP_HARVEST']=str(folder if not harvest else work/'inputs')
        (work/'inputs').mkdir(exist_ok=True)
        cargo(label,'contract-lower',run,('--lib','compare_cases','--','--test-threads=1'))
        answers.append(path.read_text().splitlines())
    del os.environ['GROUP_SEMANTIC'],os.environ['GROUP_HARVEST'],os.environ['GROUP_TRACE']
    assert answers[0] and answers[0]==answers[1],[(i,r,k) for i,(r,k) in enumerate(zip(*answers)) if r!=k][:4]
    rows=set()
    for f in folder.glob('*.rows'):
        rows.update(s+'-' if s.endswith(' ') else s for s in f.read_text().splitlines())
    assert rows
    return len(answers[0]),'\n'.join(sorted(rows))+'\n'
