"""Install just the storage bindings in a scratch copy of the game workspace."""
import hashlib
import os
from pathlib import Path
import re
import shutil
import sys
import subprocess
from prepare import order_module, poses_module

here=Path(__file__).resolve().parent
sys.path.insert(0,str(here.parents[1]/'oracle/adapter'))
from bypass import instrument

def outcomes(log):
    totals={p:dict(passed=0,failed=0,ignored=0) for p in ('exact_game_render_core','exact_game_2d')}
    for line in log.splitlines():
        if 'Running unittests' in line or 'Doc-tests ' in line:
            owner=next(p for p in totals if p in line)
        m=re.match(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',line)
        if m:
            for label,n in zip(('passed','failed','ignored'),m.groups()):
                totals[owner][label]+=int(n)
    assert 'Doc-tests' in log and all(t['passed'] for t in totals.values())
    return totals

def failures(log):
    return sorted(re.findall(r'^test (.+) \.\.\. FAILED$',log,re.M))

def diagnostics(log):
    return sorted(re.findall(r'^called .+? on an .+? value: "([0-9]+ pixels are .+)"$',log,re.M))

def integrate(run, work, rust, target, flags):
    overlay=work/'overlay'
    overlay.mkdir()
    for file in ('rust-toolchain.toml','package.json'):
        shutil.copy(rust/file,overlay)
    for folder in ('game','gpu','apple/world','android/shell'):
        shutil.copytree(rust/folder,overlay/folder,symlinks=True,
                        ignore=shutil.ignore_patterns('target','.git'))
    game=overlay/'game'
    src=game/'render-core/src'
    digest=hashlib.sha256((work/'libstorage.a').read_bytes()).hexdigest()
    binding=instrument(work,work/'abi/storage.rs')
    from answers import controls
    controls(binding)
    # Cover may allocate identity rows with no visible effect on a frame.
    # Require the Rust generation trace to detect that missing allocation.
    source=(work/'adapted.rs').read_text().replace('abi/storage.rs','witness.rs')
    (work/'control.rs').write_text(source)
    run('rustc',*flags,'-C','debug-assertions=yes','--cfg','test',work/'control.rs',
        '-Lnative='+str(work),'-lstatic=storage','-o',work/'control',cwd=game)
    truth=run('./reference')
    assert run('./control')==truth
    name='rc_pose_cover'
    fault=subprocess.run([work/'control'],cwd=work,text=True,capture_output=True,
                         env=dict(os.environ,RC_CHECK_CALL='replace_'+name),check=True)
    (work/'cover-control.log').write_text(fault.stderr+fault.stdout)
    assert 'REPLACED '+name in fault.stderr
    def streams(value):
        return [row for row in value.splitlines() if row.startswith('stream ')]
    expected,actual=streams(truth),streams(fault.stdout)
    assert len(expected)==len(actual)==5 and expected!=actual
    differences=[(a,b) for a,b in zip(expected,actual) if a!=b]
    print('Cover control refused',differences,flush=True)
    native='rc_storage_'+hashlib.sha256((str(work)+digest).encode()).hexdigest()[:16]
    deps=target/'storage-ffi'
    deps.mkdir(exist_ok=True)
    run('rustc','--edition=2021','-O','--crate-name',native,'--crate-type=rlib',
        binding,'-Lnative='+str(work),'-lstatic=storage','-o',deps/f'lib{native}.rlib',cwd=game)
    with (src/'lib.rs').open('a') as f:
        f.write(f'\nextern crate {native} as rc_native;\n')
    shutil.copy(here/'adapter/mirror.rs',src)
    for name,install in [('order.rs',order_module),('poses.rs',poses_module)]:
        path=src/name
        path.write_text(install(path.read_text()))
    for package in ('render-core','2d'):
        for path in (game/package/'tests').rglob('*'):
            if path.is_file():
                assert path.read_bytes()==(rust/path.relative_to(overlay)).read_bytes()
    env=dict(os.environ)
    os.environ.setdefault('CARGO_PROFILE_TEST_DEBUG','0')
    for name in ('RUSTFLAGS','RUSTDOCFLAGS'):
        os.environ[name]=os.environ.get(name,'')+' -L'+str(deps)
    os.environ['CARGO_TARGET_DIR']=str(target/'storage-overlay')
    cargo=['cargo','test','--offline','--locked','--no-fail-fast','-p','exact-game-render-core','-p','exact-game-2d']
    print('Storage overlay',overlay,flush=True)
    args=['--','--test-threads=2','--show-output']
    log=run(*cargo,*args,cwd=game,log='integration.log',suite=True)
    os.environ.clear()
    os.environ.update(env)
    totals=outcomes(log)
    baseline=[]
    if failures(log):
        # Keep the actual failing exits. Require identical original results
        # including diagnostics, and never accept a new or unlisted failure.
        stock=run(*cargo,*args,cwd=rust/'game',log='stock.log',suite=True)
        baseline=failures(stock)
        assert outcomes(stock)==totals and baseline==failures(log),(baseline,failures(log))
        assert diagnostics(stock)==diagnostics(log) and len(diagnostics(log))==len(baseline)
        assert len(baseline)==sum(t['failed'] for t in totals.values())
        print('Stock and adapted failures',baseline,diagnostics(log),flush=True)
    result=witness(work,game,log,digest,totals,baseline)
    result['cover_control']=differences
    return result

def witness(work,game,log,digest,totals,baseline):
    cases={}
    for group,n in [('order::tests',3),('records::payload_run_tests',8),('consumer_laws',4),
                    ('pose_ends',2),('pose_partial',3),('pose_runs',13)]:
        cases[group]=re.findall(r'test '+group+r'::([\w:]+) \.\.\. ok',log)
        assert len(cases[group])==n,(group,cases[group])
    witnesses={}
    replacements={'rc_pose_cover':'native generation trace'}
    observed=set()
    readbacks=0
    for filename in re.findall(r'Running (?:unittests src/lib.rs|tests/suite.rs|tests/screen_hud.rs) \((.*)\)',log):
        exe=game/filename
        if not exe.name.startswith(('exact_game_render_core-','suite-','screen_hud-')): continue
        cwd=game/('2d' if exe.name.startswith('screen_hud-') else 'render-core')
        def probe(mode,*args):
            p=subprocess.run([exe,*args,'--show-output','--test-threads=1'],cwd=cwd,
                timeout=300 if mode=="trace" else 45,env=dict(os.environ,RC_CHECK_CALL=mode),stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
            (work/(exe.name+'-'+mode+'.log')).write_text(p.stdout)
            return p
        trace=probe('trace')
        expected=baseline if exe.name.startswith('suite-') else []
        assert failures(trace.stdout)==expected and bool(trace.returncode)==bool(expected),trace.stdout[-1000:]
        candidates={}
        for case,body in re.findall(r'^---- ([\w:]+) stdout ----\n(.*?)(?=^---- |^successes:|\Z)',trace.stdout,re.M|re.S):
            if case in baseline: continue
            if case.startswith('pose_ends::') and 'ADAPTER:' in body and 'NOT RUN:' not in body:
                readbacks+=1
            for name in set(re.findall(r'ENTERED (rc_\w+)',body)):
                observed.add(name)
                candidates.setdefault(name,[]).append(('ADAPTER:' in body,case))
        for name in sorted(candidates.keys()-witnesses.keys()):
            for _,case in sorted(candidates[name]):
                fault=probe(name,'--exact',case)
                if fault.returncode and 'BYPASSED '+name in fault.stdout and 'test result: FAILED' in fault.stdout:
                    witnesses[name]=case
                    break
        for name in sorted(candidates.keys()-replacements.keys()):
            for _,case in sorted(candidates[name]):
                if 'should_panic' in case: continue
                fault=probe('replace_'+name,'--exact',case)
                if fault.returncode and 'REPLACED '+name in fault.stdout and 'test result: FAILED' in fault.stdout:
                    replacements[name]=case
                    break
    assert observed and not observed-replacements.keys(),sorted(observed-replacements.keys())
    assert observed and not observed-witnesses.keys(),sorted(observed-witnesses.keys())
    print('Storage tests',totals,'readbacks',readbacks,'refused bypasses',len(witnesses),'changed results',len(replacements),flush=True)
    assert readbacks==2, 'missing device readbacks'
    return dict(packages=totals,stock_failures=baseline,diagnostics=diagnostics(log),storage_cases=cases,pose_ends_readback=readbacks,
                archive_sha256=digest,refused_bypasses=witnesses,refused_replacements=replacements)
