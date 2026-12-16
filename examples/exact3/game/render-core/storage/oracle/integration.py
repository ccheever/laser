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

def integrate(run, work, rust, target):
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
    for name in ('RUSTFLAGS','RUSTDOCFLAGS'):
        os.environ[name]=os.environ.get(name,'')+' -L'+str(deps)
    os.environ['CARGO_TARGET_DIR']=str(target/'storage-overlay')
    cargo=['cargo','test','--offline','--locked','--no-fail-fast','-p','exact-game-render-core','-p','exact-game-2d']
    print('Storage overlay',overlay,flush=True)
    log=run(*cargo,'--','--test-threads=2','--show-output',cwd=game,log='integration.log')
    (work/'test-counts.txt').write_text('\n'.join(re.findall('^test result: .*$',log,re.M)))
    totals={p:dict(passed=0,ignored=0) for p in ('exact_game_render_core','exact_game_2d')}
    for line in log.splitlines():
        if 'Running unittests' in line or 'Doc-tests ' in line:
            owner=next(p for p in totals if p in line)
        m=re.match(r'test result: ok. (\d+) passed; 0 failed; (\d+) ignored',line)
        if m:
            totals[owner]['passed']+=int(m[1])
            totals[owner]['ignored']+=int(m[2])
    assert 'Doc-tests' in log and all(t['passed'] for t in totals.values())
    cases={}
    for group,n in [('order::tests',3),('records::payload_run_tests',8),('consumer_laws',4),
                    ('pose_ends',2),('pose_partial',3),('pose_runs',13)]:
        cases[group]=re.findall(r'test '+group+r'::([\w:]+) \.\.\. ok',log)
        assert len(cases[group])==n,(group,cases[group])
    witnesses={}
    observed=set()
    readbacks=0
    for filename in re.findall(r'Running (?:unittests src/lib.rs|tests/suite.rs|tests/screen_hud.rs) \((.*)\)',log):
        exe=game/filename
        if not exe.name.startswith(('exact_game_render_core-','suite-','screen_hud-')): continue
        cwd=game/('2d' if exe.name.startswith('screen_hud-') else 'render-core')
        def probe(mode,*args):
            p=subprocess.run([exe,*args,'--show-output','--test-threads=1'],cwd=cwd,
                env=dict(os.environ,RC_CHECK_CALL=mode),stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
            (work/(exe.name+'-'+mode+'.log')).write_text(p.stdout)
            return p
        trace=probe('trace')
        assert not trace.returncode,trace.stdout[-1000:]
        candidates={}
        for case,body in re.findall(r'^---- ([\w:]+) stdout ----\n(.*?)(?=^---- |^successes:|\Z)',trace.stdout,re.M|re.S):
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
    assert observed and not observed-witnesses.keys(),sorted(observed-witnesses.keys())
    print('Storage tests',totals,'readbacks',readbacks,'refused bypasses',len(witnesses),flush=True)
    assert readbacks==2, 'missing device readbacks'
    return dict(packages=totals,storage_cases=cases,pose_ends_readback=readbacks,
                archive_sha256=digest,refused_bypasses=witnesses)
