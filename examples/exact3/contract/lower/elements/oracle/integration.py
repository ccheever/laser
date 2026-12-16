import os,re,hashlib,subprocess
from adapter import proof
from pathlib import Path

def bridge(root,work,run):
    proof.instrument(work)
    run('ffi','rustc','--edition=2021','-O','--crate-name','element_k','--crate-type=rlib','instrumented.rs','-L','.','-lstatic=elements','-o','libelement_k.rlib')
    flags='\x1f'.join(['-L',f'dependency={work}','--extern',f'element_k={work}/libelement_k.rlib'])
    os.environ.update(CARGO_ENCODED_RUSTFLAGS=flags,CARGO_ENCODED_RUSTDOCFLAGS=flags)

def suite(dest,work,run,label,package):
    marker=work/(label+'.trace')
    if marker.exists(): marker.unlink()
    os.environ['ELEMENT_TRACE']=str(marker)
    log=run(label,'cargo','test','--offline','--locked','--no-fail-fast','-p',package,cwd=dest)
    counts=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',log)
    passed,failed,ignored=[sum(map(int,x)) for x in zip(*counts)]
    assert passed and not failed
    seen=sorted(set(marker.read_text().splitlines())) if marker.exists() else []
    return dict(passed=passed,ignored=ignored,ran_k=all(f in seen for f in proof.entries.values()),operations=seen)

def observe(src,root):
    path=src/'src/lib.rs'
    code=path.read_text()
    begin=code.index('        let step = self\n            .prepare_element')
    end=code.index('        self.svg_depth +=',begin)
    path.write_text(code[:begin]+(root/'oracle/observe.rs').read_text()+code[end:])

def paired(root,work,tree,run,stage,record=False):
    from adapter.install import install
    dest=work/'integrated'
    bridge(root,work,run)
    reports={}
    reference=None
    outcomes=set()
    for use_k in [False,True]:
        crate=stage(tree,dest)
        if use_k: install(crate)
        observe(crate,root)
        mode='adapter' if use_k else 'stock'
        capture=work/(mode+'.tsv')
        capture.unlink(missing_ok=True)
        seed=Path(str(capture)+'.seed')
        seed.unlink(missing_ok=True)
        os.environ['ELEMENT_CAPTURE']=str(capture)
        for package in ('contract-lower','exact-core-eval'):
            label=mode+'-'+package
            result=suite(dest,work,run,label,package)
            print(label,result,flush=True)
            assert result['ran_k']==use_k
            reports[label]=result
        controls=proof.compare(mode,work,crate,run)
        assert all(observed==use_k for observed in controls.values())
        reports[mode+'_consumes_result']=controls
        # The test deliberately selects a wrong sibling by randomized
        # HashMap order. Compare whole ordered traces, never individual
        # records picked independently from different runs.
        choices={seed.read_bytes()}
        liblog=(work/(mode+'-contract-lower.log')).read_text()
        binary=re.search(r'Running unittests src/lib.rs \(([^)]+)\)',liblog)[1]
        name='sharing::tests::shared_expression_keeps_siblings_isolated_and_respects_callback_shadowing'
        extra=work/(mode+'.repeat')
        other=Path(str(extra)+'.seed')
        extra.unlink(missing_ok=True)
        for _ in range(128):
            other.unlink(missing_ok=True)
            test=subprocess.run([binary,name,'--exact'],env=dict(os.environ,ELEMENT_CAPTURE=str(extra)),cwd=crate,capture_output=True,check=True)
            assert b'1 passed' in test.stdout
            choices.add(other.read_bytes())
        assert all(choices)
        if use_k:
            assert choices==outcomes, 'unexpected seeded trace'
        else:
            outcomes=choices
        reports[mode+'_seeded']={'runs':129,'test':name,'traces':sorted(hashlib.sha256(c).hexdigest() for c in choices)}
        del os.environ['ELEMENT_CAPTURE']
        rows=sorted(capture.read_text().splitlines())
        assert rows and all(len(r.split('\t'))==3 for r in rows)
        if use_k:
            if rows!=reference:
                import collections
                diff=collections.Counter(reference)-collections.Counter(rows)
                raise ValueError(('mismatch',len(rows),len(reference),list(diff.items())[:3]))
        else:
            reference=rows
            path=work/'visits.tsv'
            path.write_text('\n'.join(rows)+'\n')
            reports['visits_sha256']=hashlib.sha256(path.read_bytes()).hexdigest()
    expected=set((root/'oracle/adapter/operations.txt').read_text().split())
    seen=set().union(*(reports['adapter-'+p]['operations'] for p in ('contract-lower','exact-core-eval')))
    reports['unvisited_operations']=sorted(expected-seen)
    assert {'cl_elements_resolve','cl_elements_attach','cl_elements_style_rows'}<=seen
    reports['entries']=len(proof.entries)
    reports['bypasses_refused']=sum(not v for v in reports['stock_consumes_result'].values())
    reports['visits']=len(rows)
    reports['seeded_visits']=len(seed.read_bytes().splitlines())
    reports['refusals']=sum('\terr\t' in row for row in rows)
    return reports
