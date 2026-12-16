"""Exercise public adapters against Rust, then prove adapter skips fail."""
import os, re, shutil, subprocess

def install(oracle,repo,raw):
    tests=repo/'contract/lower/tests'
    folder=tests/'term_adapter_surface'
    folder.mkdir()
    shutil.copyfile(oracle/'adapter_surface.rs',tests/'term_adapter_surface.rs')
    shutil.copyfile(oracle/'cases.rs',folder/'cases.rs')
    before,sep,_=raw.partition('\ntarget ')
    assert sep and before
    (folder/'plans.txt').write_text(before+'\n')
    return len(before.splitlines())

# Each fault replaces one K call in the integrated adapter. A skip that
# returns a wrong answer must fail a test. A skip that returns what Rust
# would return passes the tests, and the entry trace must miss it.
SURFACE=['--test','term_adapter_surface','--','public_queries_match_rust','--exact']
FAULTS=[
    ('Q1a','k::cl_termination_check_iteration_sites(&self.visits.m).unwrap() as usize','0',SURFACE,
     'cl_termination_check_iteration_sites'),
    ('Q1b','k::cl_termination_check_has_warnings(&self.visits.m).unwrap()','!self.bounds.is_empty()',SURFACE,
     'cl_termination_check_has_warnings'),
    ('Q1c','k::cl_termination_site_bound_holds_for_all_admitted_values(tag, n).unwrap()','tag == 0',[],
     'cl_termination_site_bound_holds_for_all_admitted_values'),
    ('Q1d','k::cl_termination_site_bound_holds_for_all_admitted_values(tag, n).unwrap()',
     'tag == 0 && n <= LIST_STEP_LIMIT',[],'cl_termination_site_bound_holds_for_all_admitted_values'),
    ('Q1e','k::cl_termination_check_coverage(m).unwrap()',
     'k::ClCoverage::default()',[],'cl_termination_check_coverage'),
    # Delivery through the lead's shared cl_emit_warnings: without it the
    # outputs stay empty and no warning reaches the compiler.
    ('Q2a','k::cl_termination_emit(m, b, rows, &mut sites, &mut words, &mut text).unwrap()','0',[],
     'cl_termination_emit'),
]

def skip_faults(repo,work):
    path=repo/'contract/lower/src/termination.rs'
    original=path.read_text()
    rows=[]
    try:
        for tag,call,skip,args,entry in FAULTS:
            assert original.count(call)==1,call
            path.write_text(original.replace(call,skip))
            calls=work/(tag+'.calls')
            calls.unlink(missing_ok=True)
            result=subprocess.run(['cargo','test','--offline','--locked','-p','contract-lower','--no-fail-fast',*args],
                cwd=repo,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,
                env={**os.environ,'TERM_TRACE':str(work/(tag+'.trace')),'TERM_CALLS':str(calls)})
            (work/(tag+'.log')).write_text(result.stdout)
            assert 'error[' not in result.stdout,result.stdout[-1600:]
            failed=sorted(set(re.findall(r'^test (\S+) \.\.\. FAILED$',result.stdout,re.M)))
            reached=entry in (calls.read_text().split() if calls.exists() else [])
            assert result.returncode in (0,101),result.stdout[-1600:]
            assert failed or not reached,f'{tag} accepted: {skip}'
            assert not reached,f'{tag}: {entry} still reached'
            print('refused',tag,len(failed),'failing tests',flush=True)
            rows.append(dict(fault=tag,replaced=call,by=skip,failing_tests=failed,entry_reached=reached))
    finally:
        path.write_text(original)
    assert any(r['failing_tests'] for r in rows if r['fault'] in ('Q1a','Q1b'))
    assert all(r['failing_tests'] for r in rows if r['fault']=='Q2a')
    return rows
