"""Rerun stock and the scratch Cargo workspace without editing tests."""
import os, re, subprocess, sys
from pathlib import Path

command=['cargo','test','--offline','--locked','--no-fail-fast','-p','exact-game-tiles',
         '-p','exact-game-rigid-source','-p','exact-game-physics-sources']

def capture(s,game,adapter):
    name='adapter' if adapter else 'stock'
    log=s/(name+'.log')
    with log.open('w') as fp:
        rc=subprocess.run(command,cwd=game,stdout=fp,stderr=subprocess.STDOUT).returncode
    raw=log.read_text()
    sections=re.split(r'(?m)^\s*(?=Running |Doc-tests )',raw)
    counts={}
    outcomes={}
    linked=[]
    for block in sections:
        head=block.split('\n')[0]
        if not head.startswith(('Running ','Doc-tests ')): continue
        result=re.search(r'test result: .*? (\d+) passed; (\d+) failed; (\d+) ignored;',block)
        if not result: raise RuntimeError(block[-1000:])
        if 'physics_sources' in head: pkg='physics-sources'
        elif 'rigid_source' in head or any(x in head for x in ('tests/tiles.rs','tests/motion.rs','tests/heights.rs','tests/digest.rs','tests/tile_faces.rs')): pkg='rigid-source'
        else: pkg='tiles'
        target=head.split(' (')[0]
        counts[pkg+'/'+target]=list(map(int,result.groups()))
        for test,status in re.findall(r'(?m)^test (.+?) \.\.\. (ok|FAILED|ignored)$',block):
            outcomes[pkg+'/'+target+'/'+test]=status
        if adapter and target in ['Running tests/suite.rs','Running tests/tiles.rs','Running tests/allocations.rs']:
            binary=head.split(' (')[1].rstrip(')')
            symbols=subprocess.check_output(['nm',binary],text=True)
            for fn in ['gt_set','gt_query','gt_plan','gt_page','gt_resolve','gt_payload','gt_bind','gt_scope','gt_digest','gt_sync']:
                assert re.search(r'(?m) T _?laser_'+fn+r'$',symbols), (target,fn)
            linked.append(target)
    if not counts or (adapter and len(linked)!=3):
        raise RuntimeError(raw[-2000:])
    # A truncated transcript must not compare equal to another empty one.
    assert sum(sum(row) for row in counts.values()) == len(outcomes)
    for package in ('tiles','rigid-source','physics-sources'):
        assert any(key.startswith(package+'/') for key in outcomes),package
    failures=sorted(k for k,v in outcomes.items() if v=='FAILED')
    print(name,counts,flush=True)
    total=sum(x[1] for x in counts.values())
    assert total==len(failures)
    if rc and total==0: raise RuntimeError(raw[-2000:])
    if total:
        output=raw[raw.index('failures:'):]
        output=re.sub(r'\(\d{4,}\) panicked','panicked',output)
        output=output.replace(str(game.parent),'$RUST_TREE').replace(str(s),'$BUILD')
        output=re.sub(r'finished in [0-9.]+s','finished',output)
        Path('oracle/'+name+'-failures.txt').write_text(output)
    else:
        Path('oracle/'+name+'-failures.txt').unlink(missing_ok=True)
    return dict(exit=rc,passed=sum(v[0] for v in counts.values()),failed=total,ignored=sum(v[2] for v in counts.values()),
                counts_pass_fail_ignore=counts,failures=failures,linked=linked),outcomes

# Load each build in a separate process, even on a repeated path.
picture=['cargo','rustc','--offline','--locked','-p','exact-game-tiles','--example','picture_wait_wasm']
def picture_results(game,examples):
    ext={'linux':'libpicture_wait_wasm.so','darwin':'libpicture_wait_wasm.dylib','win32':'picture_wait_wasm.dll'}[sys.platform]
    results=[]
    for args in [[],['--','--cfg','exact_picture_wait']]:
        subprocess.run(picture+args,cwd=game,check=True)
        results.append(int(subprocess.check_output([sys.executable,'-c',
            'import ctypes, sys; print(ctypes.CDLL(sys.argv[1]).picture_arrived())',examples/ext],cwd=game)))
    return results

def integrate(s,game):
    examples=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'debug/examples'
    stock,one=capture(s,game,False)
    stock_picture=picture_results(game,examples)
    subprocess.run([sys.executable,'oracle/overlay.py'],check=True)
    adapted,two=capture(s,s/'reference/game',True)
    k_picture=picture_results(s/'reference/game',examples)
    assert stock_picture==k_picture==[1,1]
    assert subprocess.check_output([examples/'formatted'],text=True)==os.environ['GT_FIXTURE']
    actual=subprocess.check_output([examples/'fixture'],text=True)
    assert actual==os.environ['GT_FIXTURE']
    arrived=subprocess.check_output([examples/'arrival'],text=True)
    assert 'arrival modes passed 2' in arrived
    from skips import skips
    faults=skips(s,s/'reference/game',examples,(s/'stock-witness').read_bytes())
    return dict(skips=faults,commands=['rustc oracle/witness.rs','stock witness',' '.join(command)+' (stock)','python3 oracle/overlay.py',' '.join(command)+' (adapter)',
                          'nm <suite, allocations, rigid tiles>','debug/examples/fixture','debug/examples/formatted','debug/examples/arrival',
                          ' '.join(picture)+' [-- --cfg exact_picture_wait] (both modes on both trees)',
                          'ctypes.CDLL(...).picture_arrived()'],
                icd=Path(os.environ.get("VK_ICD_FILENAMES","")).name,bun=subprocess.check_output(["bun","--version"],text=True).strip(),
                stock=stock,adapter=adapted,stock_picture=stock_picture,adapter_picture=k_picture,same_results=one==two,
                adapter_outcomes=dict(sorted(two.items())),invocation_count=len(two),fixture=actual.strip(),arrival_modes=2,
                passed=faults["passed"] and one==two and stock['exit']==adapted['exit']==0)
