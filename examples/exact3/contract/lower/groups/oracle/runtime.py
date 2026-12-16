import os,subprocess,shutil,re,json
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
    # Test the installed functions before the ordinary, hook-free build.
    # This fails on a discarded answer even if the installation hashes
    # have been regenerated to include the faulty implementation.
    from entries import check
    results=check(run)
    (work/'entries.json').write_text(json.dumps(results,indent=2)+'\n')
    src=stage()
    install(src)
    # Pin the reviewed production replacements as well as exercising
    # installed predicates in the differential build. This catches a
    # production-only early return, including in a rarely used decoder.
    import hashlib
    for record in (here/'installed.sha256').read_text().splitlines():
        digest,path=record.split()
        assert hashlib.sha256((src/path).read_bytes()).hexdigest()==digest,('changed installed adapter',path)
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
            link(work,overlay,challenge=True)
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
        if not harvest:
            assert 'compare_cases::installed_answers ... ok' in (work/'actual.log').read_text()
        answers.append(path.read_text().splitlines())
    del os.environ['GROUP_SEMANTIC'],os.environ['GROUP_HARVEST'],os.environ['GROUP_TRACE']
    assert answers[0] and answers[0]==answers[1],[(i,r,k) for i,(r,k) in enumerate(zip(*answers)) if r!=k][:4]
    rows=set()
    for f in folder.glob('*.rows'):
        rows.update(s+'-' if s.endswith(' ') else s for s in f.read_text().splitlines())
    assert rows
    return len(answers[0]),'\n'.join(sorted(rows))+'\n'

def discard_probe(run):
    # Recreate the auditor's Q1 fault in the disposable test crate. Keep
    # the FFI call intact and return the original Rust value in its place.
    from adapter.install import entries
    targets=[1,4,5,6,9,22,42,45,46,49]
    by_id={int(expr):(module,name,kind) for (module,name),(expr,_,_,_,kind) in entries.items() if expr.isdecimal()}
    for op in targets:
        module,name,kind=by_id[op]
        rel=Path('contract/lower/src')/(module+'.rs')
        reference=(root/rel).read_text()
        sig=re.compile(r'\bfn '+name+r'\b[^{]*\{')
        start=sig.search(reference).end()
        body=reference[start:reference.index('\n}',start)]
        file=overlay/rel
        source=file.read_text()
        start=sig.search(source).end()
        end=source.index('\n}',start)
        call=f'let v={kind}(op,&w);'
        cut=source.index(call,start,end)+len(call)
        file.write_text(source[:cut]+'let _=&v;'+body+source[end:])
    out=run('discard','cargo','test','--offline','--locked','-p','contract-lower','--lib',
            'compare_cases::installed_answers',cwd=overlay,fail=True)
    assert f'discarded K replies {targets}' in out,out[-1400:]
    print('Refused installed Rust fallbacks after K calls for ops',targets,flush=True)
    return targets
