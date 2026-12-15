"""Compile generated bindings once, then run both suites with the same overlay."""
from pathlib import Path
import os, re, shutil, sys
from install import install
from bypass import check_install, instrument, refusals

def integrate(tree,work,run):
    overlay=work/'adapted'
    shutil.rmtree(overlay,ignore_errors=True)
    shutil.copytree(tree,overlay,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    lower=overlay/'contract/lower/src'
    install(lower)
    names=check_install(lower,tree)
    print('Retained Rust target_literal refused by binding manifest',flush=True)
    instrument(work,names)
    run('bindings','rustc','--edition=2024','--crate-type=rlib','--crate-name','cl_ffi',
        'instrumented.rs','-O','-L','.','-l','static=values','-o','libcl_ffi.rlib',rung=3)
    flags='\x1f'.join(['-L',f'dependency={work}','--extern',f'cl_ffi={work}/libcl_ffi.rlib'])
    os.environ.update(CARGO_ENCODED_RUSTFLAGS=flags,CARGO_ENCODED_RUSTDOCFLAGS=flags,RUST_TEST_THREADS='2')
    results={'retained_rust_target_literal':'refused'}
    for package in ['contract-lower','exact-core-eval']:
        trace=work/(package+'.trace')
        trace.unlink(missing_ok=True)
        os.environ['CL_VALUES_TRACE']=str(trace)
        log=run(package,'cargo','test','--offline','--locked','-p',package,cwd=overlay,rung=3)
        results[package]=counts(log)
        assert trace.exists(),package+' did not reach K'
        results[package]['calls']=sorted(set(trace.read_text().splitlines()))
        assert 'prop_value' in results[package]['calls'],package+' did not exercise prop validation'
        print(results[package],flush=True)
    results['private_probes']=adapter_replay(work,overlay,lower,run,names)
    return results

def counts(log):
    rows=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',log)
    assert rows and sum(int(t[0]) for t in rows)>0
    return dict(zip(('passed','failed','ignored'),(sum(map(int,c)) for c in zip(*rows))))

def adapter_replay(work,overlay,lower,run,names):
    """Run the same private observers after the stock suites, against the adapter."""
    original=work/'reference/contract/lower/src/values'
    for file in ('values_capture.rs','original_cases.rs','tests.rs'):
        shutil.copy(original/file,lower/'values'/file)
    with (lower/'values.rs').open('a') as f:
        f.write('\n#[cfg(test)] mod values_capture;\n')
    ov=lower/'overflow.rs'
    ov.write_text(ov.read_text().replace("Overflow<'a>(Vec<Case","Overflow<'a>(pub(crate) Vec<Case"))
    output=work/'adapted.tsv'
    trace=work/'observed.trace'
    trace.unlink(missing_ok=True)
    output.unlink(missing_ok=True)
    os.environ.update(CL_VALUES_VECTORS=str(output),CL_VALUES_TRACE=str(trace))
    log=run('adapter_replay','cargo','test','--offline','--locked','-p','contract-lower','--lib',
        'values::values_capture::','--','--test-threads=1',cwd=overlay,rung=3)
    assert counts(log)==counts((work/'harvest.log').read_text())
    a=(work/'answers.tsv').read_text().splitlines()
    b=output.read_text().splitlines()
    assert len(a)==len(b)
    for i,(expected,actual) in enumerate(zip(a,b)):
        assert expected==actual,(i,expected[:250],actual[:250])
    assert (work/'answers.tsv.bindings').read_bytes()==(work/'adapted.tsv.bindings').read_bytes()
    verdicts=refusals(work,log,names)
    remaining={k:v for k,v in verdicts.items() if v!='refused'}
    assert not remaining,remaining
    print(len(verdicts),'individual binding bypasses refused',flush=True)
    return dict(bypasses=verdicts,vectors=len(b),calls=sorted(set(trace.read_text().splitlines())))
